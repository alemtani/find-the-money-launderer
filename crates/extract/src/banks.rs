//! Bank countries, bank names and account numbers (DESIGN.md §5.3).
//!
//! A bank's country comes from its dataset name. Names come from the scenario's authored
//! per-country lists (content, never code); number styles are each country's published format.

use std::collections::{BTreeMap, BTreeSet};

use rand::seq::SliceRandom;
use rand::{Rng, RngExt};
use scenario::Currency;
use serde::Deserialize;

use crate::{DatasetAccount, ExtractError};

/// A scenario's authored bank names (content, DECISIONS.md "Profiles and decoys").
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BankNames {
    /// The scenario's own bank.
    pub ours: String,
    /// Names for every other bank, by country ([`bank_country`]). A list may hold spares.
    pub by_country: BTreeMap<String, Vec<String>>,
}

/// How a country writes an account number. In the templates `#` is a digit, `@` an uppercase
/// letter and `*` a bech32 character; anything else is written as it is.
pub(crate) struct Country {
    /// The country as HI-Small names it in "*Country* Bank #N".
    prefix: &'static str,
    name: &'static str,
    /// The bank's home currency.
    currency: Currency,
    /// An IBAN's country code; `None` for a domestic style.
    iban: Option<&'static str>,
    /// The part every account at one bank shares (sort code, bank code), if the style has one;
    /// a domestic one ends with what separates it from the account part.
    bank: Option<&'static str>,
    account: &'static str,
}

/// A country whose numbers are IBANs: bank part, then account part, as the IBAN registry
/// lays out its BBAN.
macro_rules! iban {
    ($prefix:literal, $currency:ident, $code:literal, $bank:literal, $account:literal) => {
        Country {
            prefix: $prefix,
            name: $prefix,
            currency: Currency::$currency,
            iban: Some($code),
            bank: Some($bank),
            account: $account,
        }
    };
}

/// A country with its own domestic style: bank part, then account part.
macro_rules! domestic {
    ($prefix:literal, $name:literal, $currency:ident, $bank:literal, $account:literal) => {
        Country {
            prefix: $prefix,
            name: $name,
            currency: Currency::$currency,
            iban: None,
            bank: Some($bank),
            account: $account,
        }
    };
}

/// Banks named any other way ("First Bank of Miami", "Oasis Thrift") are American. Routing
/// numbers start with 0 (real ones start 00 to 12): nine digits starting "80" would read as a
/// dataset account ID to scenario lint.
const UNITED_STATES: Country = domestic!("", "United States", USD, "ABA 0######## ", "##########");

/// Every "*Country* Bank #N" country in HI-Small. IBAN layouts (bank part, then account part)
/// follow the IBAN registry; "Crytpo" is the dataset's spelling.
const COUNTRIES: [Country; 33] = [
    domestic!("Australia", "Australia", AUD, "BSB ###-### ", "########"),
    iban!("Austria", EUR, "AT", "#####", "###########"),
    iban!("Belgium", EUR, "BE", "###", "#########"),
    domestic!("Brazil", "Brazil", BRL, "Ag. #### ", "C/C #####-#"),
    domestic!("Canada", "Canada", CAD, "#####-### ", "#######"),
    domestic!("China", "China", CNY, "62####", "#############"),
    iban!("Croatia", EUR, "HR", "#######", "##########"),
    Country {
        prefix: "Crytpo",
        name: "Crypto",
        currency: Currency::BTC,
        iban: None,
        bank: None,
        account: "bc1q**************************************",
    },
    iban!("Cyprus", EUR, "CY", "########", "################"),
    iban!("Estonia", EUR, "EE", "##", "##############"),
    iban!("Finland", EUR, "FI", "###", "###########"),
    iban!("France", EUR, "FR", "##########", "#############"),
    iban!("Germany", EUR, "DE", "########", "##########"),
    iban!("Greece", EUR, "GR", "#######", "################"),
    domestic!(
        "India",
        "India",
        INR,
        "IFSC @@@@0###### ",
        "A/C ###########"
    ),
    iban!("Ireland", EUR, "IE", "@@@@######", "########"),
    iban!("Israel", ILS, "IL", "######", "#############"),
    iban!("Italy", EUR, "IT", "@##########", "############"),
    domestic!("Japan", "Japan", JPY, "####-### ", "#######"),
    iban!("Latvia", EUR, "LV", "@@@@", "#############"),
    iban!("Lithuania", EUR, "LT", "#####", "###########"),
    iban!("Luxembourg", EUR, "LU", "###", "#############"),
    iban!("Malta", EUR, "MT", "@@@@#####", "##################"),
    domestic!("Mexico", "Mexico", MXN, "### ### ", "########### #"),
    iban!("Netherlands", EUR, "NL", "@@@@", "##########"),
    iban!("Portugal", EUR, "PT", "########", "#############"),
    domestic!(
        "Russia",
        "Russia",
        RUB,
        "BIK 04####### ",
        "####################"
    ),
    iban!("Saudi Arabia", SAR, "SA", "##", "##################"),
    iban!("Slovakia", EUR, "SK", "####", "################"),
    iban!("Slovenia", EUR, "SI", "#####", "##########"),
    iban!("Spain", EUR, "ES", "########", "############"),
    iban!("Switzerland", CHF, "CH", "#####", "############"),
    domestic!("UK", "United Kingdom", GBP, "##-##-## ", "########"),
];

/// Draws [`fresh`] makes before it gives up.
const MAX_DRAWS: usize = 1000;

const BECH32: &[u8; 32] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

impl Country {
    pub(crate) fn name(&self) -> &'static str {
        self.name
    }
}

fn country_of(dataset_name: &str) -> Option<&'static Country> {
    match dataset_name.rsplit_once(" Bank #") {
        Some((prefix, _)) => COUNTRIES.iter().find(|c| c.prefix == prefix),
        None => Some(&UNITED_STATES),
    }
}

/// The country of a bank with this HI-Small name: "UK Bank #29" is the United Kingdom,
/// "Crytpo Bank #5" is Crypto, and a name without "Bank #N" is the United States. `None` for a
/// "*X* Bank #N" whose *X* isn't one of the dataset's countries.
pub fn bank_country(dataset_name: &str) -> Option<&'static str> {
    country_of(dataset_name).map(|c| c.name)
}

/// The home currency of a bank with this HI-Small name, from its country ([`bank_country`]):
/// "UK Bank #29" is GBP, "Crytpo Bank #5" BTC. `None` where `bank_country` has none.
pub fn home_currency(dataset_name: &str) -> Option<Currency> {
    country_of(dataset_name).map(|c| c.currency)
}

/// The country of every bank in `banks`, from its dataset name.
pub(crate) fn countries(
    dataset_names: &BTreeMap<String, String>,
    banks: &BTreeSet<&String>,
) -> Result<BTreeMap<String, &'static Country>, ExtractError> {
    banks
        .iter()
        .map(|bank| {
            let name = &dataset_names[*bank];
            let country =
                country_of(name).ok_or_else(|| ExtractError::UnknownBankCountry(name.clone()))?;
            Ok(((*bank).clone(), country))
        })
        .collect()
}

/// Every bank's name: ours as given, every other from its country's list, shuffled. Only the
/// seed and which banks are in which country decide it, never what their accounts do.
pub(crate) fn bank_names(
    countries: &BTreeMap<String, &Country>,
    ours: &str,
    names: &BankNames,
    rng: &mut impl Rng,
) -> Result<BTreeMap<String, String>, ExtractError> {
    let mut seen = BTreeSet::new();
    for name in std::iter::once(&names.ours).chain(names.by_country.values().flatten()) {
        if !seen.insert(name) {
            return Err(ExtractError::BankNameTwice(name.clone()));
        }
    }
    let mut by_country: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
    for (bank, country) in countries.iter().filter(|(b, _)| *b != ours) {
        by_country.entry(country.name).or_default().push(bank);
    }
    let mut out = BTreeMap::from([(ours.to_string(), names.ours.clone())]);
    for (country, banks) in by_country {
        let mut list = names.by_country.get(country).cloned().unwrap_or_default();
        if list.len() < banks.len() {
            return Err(ExtractError::TooFewBankNames {
                country: country.to_string(),
                banks: banks.len(),
                names: list.len(),
            });
        }
        list.shuffle(rng);
        out.extend(banks.into_iter().cloned().zip(list));
    }
    Ok(out)
}

/// A number for every account in its bank's country's style. Accounts at one bank share its
/// bank part; banks never share one; no two accounts share a number.
pub(crate) fn account_numbers(
    countries: &BTreeMap<String, &Country>,
    accounts: &BTreeSet<&DatasetAccount>,
    rng: &mut impl Rng,
) -> BTreeMap<DatasetAccount, String> {
    let mut used = BTreeSet::new();
    let bank_parts: BTreeMap<&String, String> = countries
        .iter()
        .map(|(bank, c)| {
            let part = match c.bank {
                Some(template) => fresh(&mut used, || expand(template, rng)),
                None => String::new(),
            };
            (bank, part)
        })
        .collect();
    accounts
        .iter()
        .map(|a| {
            let c = countries[&a.bank];
            let part = &bank_parts[&a.bank];
            ((*a).clone(), fresh(&mut used, || number(c, part, rng)))
        })
        .collect()
}

/// The first value `draw` gives that isn't in `used`, added to it. Every template has room for
/// far more values than a scenario has banks or accounts, so running out means a broken one.
fn fresh(used: &mut BTreeSet<String>, draw: impl FnMut() -> String) -> String {
    std::iter::repeat_with(draw)
        .take(MAX_DRAWS)
        .find(|value| used.insert(value.clone()))
        .expect("a template with room for every bank and account")
}

fn expand(template: &str, rng: &mut impl Rng) -> String {
    template
        .chars()
        .map(|c| match c {
            '#' => char::from(b'0' + rng.random_range(0..10u8)),
            '@' => char::from(b'A' + rng.random_range(0..26u8)),
            '*' => char::from(BECH32[rng.random_range(0..BECH32.len())]),
            other => other,
        })
        .collect()
}

fn number(c: &Country, bank_part: &str, rng: &mut impl Rng) -> String {
    let account = expand(c.account, rng);
    let Some(code) = c.iban else {
        return format!("{bank_part}{account}");
    };
    let bban = format!("{bank_part}{account}");
    let check = 98 - mod97(&format!("{bban}{code}00"));
    let compact: Vec<char> = format!("{code}{check:02}{bban}").chars().collect();
    let groups: Vec<String> = compact.chunks(4).map(String::from_iter).collect();
    groups.join(" ")
}

/// The ISO 7064 remainder an IBAN check uses: letters count as 10 to 35.
fn mod97(text: &str) -> u32 {
    text.chars().fold(0, |r, c| {
        let v = c.to_digit(36).expect("an IBAN is letters and digits");
        (r * if v < 10 { 10 } else { 100 } + v) % 97
    })
}
