//! Disguise (DESIGN.md §5.3): opaque transaction, account and bank IDs and the time-of-day warp,
//! all drawn from the scenario's seed. Nothing here is derived from a dataset ID.

use std::collections::{BTreeMap, BTreeSet};

use chacha20::ChaCha20Rng;
use rand::seq::SliceRandom;
use rand::{Rng, RngExt, SeedableRng};
use scenario::{AccountId, BankId, Minute, TxnId};

use crate::banks::{BankNames, account_numbers, bank_names, countries};
use crate::{DatasetAccount, ExtractError, RawTxn, Selection};

/// Minutes between the warp's knots: 00:00, 06:00, 12:00, 18:00 and 24:00.
const KNOT_SPACING: Minute = 360;

/// The characters of an opaque ID after its prefix: Crockford's base32, lowercase.
const ID_ALPHABET: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

/// Characters in an opaque ID after its prefix. Eight keeps every ID clear of lint's dataset ID
/// check, which looks for nine-character words.
const ID_LEN: usize = 8;

/// The scenario's random generator: ChaCha20, seeded from `Config::seed`. `chacha20` and `rand`
/// are pinned exactly in the workspace `Cargo.toml`, so a seed draws the same values everywhere.
pub fn seeded_rng(seed: u64) -> ChaCha20Rng {
    ChaCha20Rng::seed_from_u64(seed)
}

/// One increasing piecewise-linear map of the day, shared by every day of a scenario.
///
/// Its knots sit every six hours. Midnight at both ends stays put, so no minute leaves its day;
/// each inner knot moves by at most [`TimeWarp::MAX_SHIFT`] minutes. Every piece then has a
/// slope between 0.5 and 1.5, so the map is strictly increasing; rounded to whole minutes it
/// never decreases, and where it compresses two neighbouring minutes can round to one.
/// Transaction IDs keep the order there ([`disguise`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeWarp {
    /// (minute in, minute out), increasing in both.
    knots: [(Minute, Minute); 5],
}

impl TimeWarp {
    /// The most an inner knot moves, either way (DESIGN.md §5.3's default).
    pub const MAX_SHIFT: i16 = 90;

    /// A warp with each inner knot moved by a uniform whole number of minutes in ±90.
    pub fn random(rng: &mut impl Rng) -> Self {
        let mut shift = || rng.random_range(-Self::MAX_SHIFT..=Self::MAX_SHIFT);
        let shifts = [shift(), shift(), shift()];
        Self::from_shifts(shifts).expect("every shift is drawn within MAX_SHIFT")
    }

    /// The warp whose knots at 06:00, 12:00 and 18:00 move by `shifts` minutes; `None` if one
    /// moves more than [`TimeWarp::MAX_SHIFT`].
    pub fn from_shifts(shifts: [i16; 3]) -> Option<Self> {
        let mut knots = [(0, 0); 5];
        for (i, shift) in shifts.into_iter().enumerate() {
            if shift.abs() > Self::MAX_SHIFT {
                return None;
            }
            let at = KNOT_SPACING * (i as Minute + 1);
            knots[i + 1] = (at, at.checked_add_signed(shift).expect("knots are past 90"));
        }
        knots[4] = (4 * KNOT_SPACING, 4 * KNOT_SPACING);
        Some(Self { knots })
    }

    /// The warped minute: on the line between the knots either side, rounded half up.
    pub fn apply(&self, minute: Minute) -> Minute {
        let piece = usize::from(minute / KNOT_SPACING);
        let ((x0, y0), (x1, y1)) = (self.knots[piece], self.knots[piece + 1]);
        let (run, rise) = (u32::from(x1 - x0), u32::from(y1 - y0));
        let up = (2 * u32::from(minute - x0) * rise + run) / (2 * run);
        y0 + Minute::try_from(up).expect("a piece rises less than a day")
    }
}

/// Opaque IDs for everything in a [`Selection`], and its time-of-day warp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disguise {
    /// Every visible transaction and hidden hop, by dataset row. The IDs sort in the dataset's
    /// (day, minute, row) order, so the loader's (day, minute, ID) order is the dataset's even
    /// where the warp merged two minutes. They're random, so they leave no gap where a hidden
    /// hop sits.
    pub txns: BTreeMap<u64, TxnId>,
    /// Every account in a transaction or hidden hop, and every client account. Assigned in
    /// random order, so they carry no dataset order.
    pub accounts: BTreeMap<DatasetAccount, AccountId>,
    /// Every bank of those accounts, by dataset bank ID. Assigned in random order.
    pub banks: BTreeMap<String, BankId>,
    pub warp: TimeWarp,
    pub bank_countries: BTreeMap<String, String>,
    pub bank_names: BTreeMap<String, String>,
    pub account_numbers: BTreeMap<DatasetAccount, String>,
}

/// The disguise of `selection` for a scenario's seed. The same seed gives the same disguise.
pub fn disguise(
    selection: &Selection,
    seed: u64,
    names: &BankNames,
) -> Result<Disguise, ExtractError> {
    let mut rng = seeded_rng(seed);
    let warp = TimeWarp::random(&mut rng);
    let mut txns: Vec<&RawTxn> = selection
        .transactions
        .iter()
        .chain(&selection.hidden_hops)
        .collect();
    let accounts: BTreeSet<&DatasetAccount> = txns
        .iter()
        .flat_map(|t| [&t.from, &t.to])
        .chain(selection.client_accounts.values().flatten())
        .collect();
    let banks: BTreeSet<&String> = accounts.iter().map(|a| &a.bank).collect();
    let mut bank_ids = ids(&mut rng, "bk_", banks.len());
    bank_ids.shuffle(&mut rng);
    let mut account_ids = ids(&mut rng, "acc_", accounts.len());
    account_ids.shuffle(&mut rng);
    txns.sort_by_key(|t| (t.day, t.minute, t.row));
    let txn_ids = ids(&mut rng, "txn_", txns.len());
    let countries = countries(&selection.bank_names, &banks)?;
    let bank_names = bank_names(&countries, &selection.bank, names, &mut rng)?;
    let account_numbers = account_numbers(&countries, &accounts, &mut rng);
    Ok(Disguise {
        txns: assign(txns.iter().map(|t| &t.row), txn_ids, TxnId),
        accounts: assign(accounts, account_ids, AccountId),
        banks: assign(banks, bank_ids, BankId),
        warp,
        bank_countries: countries
            .iter()
            .map(|(b, c)| (b.clone(), c.name().to_string()))
            .collect(),
        bank_names,
        account_numbers,
    })
}

/// `n` distinct random IDs, in sorted order. Each pass adds at most one, so `!=` stops at `n`.
fn ids(rng: &mut impl Rng, prefix: &str, n: usize) -> Vec<String> {
    let mut ids = BTreeSet::new();
    while ids.len() != n {
        let tail =
            (0..ID_LEN).map(|_| char::from(ID_ALPHABET[rng.random_range(0..ID_ALPHABET.len())]));
        ids.insert(prefix.chars().chain(tail).collect::<String>());
    }
    ids.into_iter().collect()
}

/// Pairs each key with the ID at its position.
fn assign<'a, K: Ord + Clone + 'a, V>(
    keys: impl IntoIterator<Item = &'a K>,
    ids: Vec<String>,
    id: fn(String) -> V,
) -> BTreeMap<K, V> {
    keys.into_iter()
        .cloned()
        .zip(ids.into_iter().map(id))
        .collect()
}
