//! Bank countries, bank names and account numbers. Hand-worked values: tests/data/EXPECTED.md,
//! "Bank names and account numbers"; number styles from each country's published format.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{bank_names, config_text, data_dir, disguised, select_in};
use extract::{
    BankNames, DatasetAccount, Disguise, ExtractError, RawTxn, Selection, bank_country, disguise,
    home_currency,
};
use iban::{Iban, IbanLike};
use proptest::prelude::*;
use regex::Regex;
use scenario::{ClientId, Currency, PaymentFormat};

fn selection() -> Selection {
    select_in(&data_dir(), &config_text()).unwrap()
}

fn acct(bank: &str, account: &str) -> DatasetAccount {
    DatasetAccount {
        bank: bank.into(),
        account: account.into(),
    }
}

fn raw(row: u64, from: &DatasetAccount, to: &DatasetAccount) -> RawTxn {
    RawTxn {
        row,
        day: 1,
        minute: 600,
        from: from.clone(),
        to: to.clone(),
        amount_paid: 1.0,
        currency_paid: Currency::USD,
        amount_received: 1.0,
        currency_received: Currency::USD,
        format: PaymentFormat::Ach,
        laundering: false,
    }
}

fn names_with(edit: impl FnOnce(&mut BankNames)) -> BankNames {
    let mut names = bank_names();
    edit(&mut names);
    names
}

fn numbers_at<'a>(d: &'a Disguise, bank: &str) -> Vec<&'a str> {
    d.account_numbers
        .iter()
        .filter(|(a, _)| a.bank == bank)
        .map(|(_, n)| n.as_str())
        .collect()
}

fn assert_shape(number: &str, pattern: &str) {
    let re = Regex::new(&format!("^{pattern}$")).unwrap();
    assert!(re.is_match(number), "{number:?} doesn't match {pattern}");
}

// ---- Countries from dataset names -----------------------------------------------------------

#[test]
fn a_country_bank_takes_its_country_and_uk_is_spelled_out() {
    assert_eq!(bank_country("Germany Bank #18"), Some("Germany"));
    assert_eq!(bank_country("Saudi Arabia Bank #3"), Some("Saudi Arabia"));
    assert_eq!(bank_country("UK Bank #29"), Some("United Kingdom"));
}

#[test]
fn a_crytpo_bank_is_crypto() {
    assert_eq!(bank_country("Crytpo Bank #5"), Some("Crypto"));
}

#[test]
fn a_name_without_bank_and_a_number_is_american() {
    assert_eq!(bank_country("First Bank of Miami"), Some("United States"));
    assert_eq!(bank_country("Oasis Thrift"), Some("United States"));
}

#[test]
fn an_unknown_country_has_none() {
    assert_eq!(bank_country("Atlantis Bank #4"), None);
}

/// Each dataset country's currency: the euro for the euro area (Croatia since 2023), Bitcoin
/// for Crypto, every other its own; all are among HI-Small's 15.
const HOME_CURRENCIES: [(&str, Currency); 33] = [
    ("Australia", Currency::AUD),
    ("Austria", Currency::EUR),
    ("Belgium", Currency::EUR),
    ("Brazil", Currency::BRL),
    ("Canada", Currency::CAD),
    ("China", Currency::CNY),
    ("Croatia", Currency::EUR),
    ("Crytpo", Currency::BTC),
    ("Cyprus", Currency::EUR),
    ("Estonia", Currency::EUR),
    ("Finland", Currency::EUR),
    ("France", Currency::EUR),
    ("Germany", Currency::EUR),
    ("Greece", Currency::EUR),
    ("India", Currency::INR),
    ("Ireland", Currency::EUR),
    ("Israel", Currency::ILS),
    ("Italy", Currency::EUR),
    ("Japan", Currency::JPY),
    ("Latvia", Currency::EUR),
    ("Lithuania", Currency::EUR),
    ("Luxembourg", Currency::EUR),
    ("Malta", Currency::EUR),
    ("Mexico", Currency::MXN),
    ("Netherlands", Currency::EUR),
    ("Portugal", Currency::EUR),
    ("Russia", Currency::RUB),
    ("Saudi Arabia", Currency::SAR),
    ("Slovakia", Currency::EUR),
    ("Slovenia", Currency::EUR),
    ("Spain", Currency::EUR),
    ("Switzerland", Currency::CHF),
    ("UK", Currency::GBP),
];

#[test]
fn every_dataset_country_has_its_home_currency() {
    for (prefix, currency) in HOME_CURRENCIES {
        let name = format!("{prefix} Bank #12");
        assert_eq!(home_currency(&name), Some(currency), "{name}");
    }
}

#[test]
fn an_american_bank_uses_dollars_and_an_unknown_country_has_no_currency() {
    assert_eq!(
        home_currency("Savings Bank of Nowhere"),
        Some(Currency::USD)
    );
    assert_eq!(home_currency("Atlantis Bank #4"), None);
}

#[test]
fn every_bank_gets_its_country() {
    let d = disguised(&selection(), 42);
    let expected = BTreeMap::from([
        ("10".to_string(), "United Kingdom".to_string()),
        ("220".to_string(), "Germany".to_string()),
        ("3301".to_string(), "Japan".to_string()),
        ("7".to_string(), "United States".to_string()),
        ("99".to_string(), "Crypto".to_string()),
    ]);
    assert_eq!(d.bank_countries, expected);
}

#[test]
fn a_bank_in_an_unknown_country_is_refused() {
    let mut s = selection();
    s.bank_names
        .insert("220".into(), "Atlantis Bank #220".into());
    let err = disguise(&s, 42, &bank_names()).unwrap_err();
    assert!(
        matches!(&err, ExtractError::UnknownBankCountry(n) if n == "Atlantis Bank #220"),
        "{err}"
    );
}

// ---- Bank names -----------------------------------------------------------------------------

#[test]
fn ours_takes_its_given_name_and_the_others_their_countrys() {
    let d = disguised(&selection(), 42);
    let expected = BTreeMap::from([
        ("10".to_string(), "Ashgrove Bank".to_string()),
        ("220".to_string(), "Rheinwald Bank".to_string()),
        ("3301".to_string(), "Sakuragi Bank".to_string()),
        ("7".to_string(), "Prairie Savings".to_string()),
        ("99".to_string(), "Coinvault".to_string()),
    ]);
    assert_eq!(d.bank_names, expected);
}

#[test]
fn a_country_with_fewer_names_than_banks_is_refused() {
    let names = names_with(|n| {
        n.by_country.remove("Germany");
    });
    let err = disguise(&selection(), 42, &names).unwrap_err();
    assert!(
        matches!(&err, ExtractError::TooFewBankNames { country, banks: 1, names: 0 } if country == "Germany"),
        "{err}"
    );
}

#[test]
fn a_name_listed_for_two_countries_is_refused() {
    let names = names_with(|n| n.by_country.get_mut("Japan").unwrap()[0] = "Kestrel Bank".into());
    let err = disguise(&selection(), 42, &names).unwrap_err();
    assert!(
        matches!(&err, ExtractError::BankNameTwice(n) if n == "Kestrel Bank"),
        "{err}"
    );
}

#[test]
fn a_name_listed_twice_in_one_country_is_refused() {
    let names = names_with(|n| {
        let uk = n.by_country.get_mut("United Kingdom").unwrap();
        uk.push("Kestrel Bank".into());
    });
    let err = disguise(&selection(), 42, &names).unwrap_err();
    assert!(
        matches!(&err, ExtractError::BankNameTwice(n) if n == "Kestrel Bank"),
        "{err}"
    );
}

#[test]
fn a_listed_name_equal_to_ours_is_refused() {
    let names =
        names_with(|n| n.by_country.get_mut("Germany").unwrap()[0] = "Ashgrove Bank".into());
    let err = disguise(&selection(), 42, &names).unwrap_err();
    assert!(
        matches!(&err, ExtractError::BankNameTwice(n) if n == "Ashgrove Bank"),
        "{err}"
    );
}

/// With four German names for one German bank, 32 seeds giving it the same name would happen
/// by chance with odds 4 × (1/4)^32.
#[test]
fn which_listed_name_a_bank_gets_depends_on_the_seed() {
    let names = names_with(|n| {
        let de = n.by_country.get_mut("Germany").unwrap();
        de.extend(["Elbtal Bank", "Moselring Bank", "Taunusberg Bank"].map(String::from));
    });
    let s = selection();
    let given: BTreeSet<String> = (0..32)
        .map(|seed| disguise(&s, seed, &names).unwrap().bank_names["220"].clone())
        .collect();
    assert!(given.len() > 1, "{given:?}");
}

// ---- Account numbers, synthetic dataset -----------------------------------------------------

#[test]
fn every_account_gets_a_number() {
    let d = disguised(&selection(), 42);
    let numbered: BTreeSet<&DatasetAccount> = d.account_numbers.keys().collect();
    assert_eq!(numbered, d.accounts.keys().collect());
}

#[test]
fn uk_accounts_have_a_sort_code_and_account_number_and_share_their_banks_sort_code() {
    let d = disguised(&selection(), 42);
    let numbers = numbers_at(&d, "10");
    assert_eq!(numbers.len(), 8);
    numbers
        .iter()
        .for_each(|n| assert_shape(n, r"\d{2}-\d{2}-\d{2} \d{8}"));
    let sort_codes: BTreeSet<&str> = numbers.iter().map(|n| &n[..8]).collect();
    assert_eq!(sort_codes.len(), 1, "{numbers:?}");
}

#[test]
fn german_accounts_are_valid_ibans_that_share_their_banks_code() {
    let d = disguised(&selection(), 42);
    let numbers = numbers_at(&d, "220");
    assert_eq!(numbers.len(), 2);
    let ibans: Vec<Iban> = numbers.iter().map(|n| n.parse().unwrap()).collect();
    assert!(ibans.iter().all(|i| i.country_code() == "DE"));
    assert_eq!(ibans[0].bank_identifier(), ibans[1].bank_identifier());
    numbers
        .iter()
        .for_each(|n| assert_shape(n, r"DE\d{2}( \d{4}){4} \d{2}"));
}

#[test]
fn japanese_accounts_share_their_bank_and_branch() {
    let d = disguised(&selection(), 42);
    let numbers = numbers_at(&d, "3301");
    numbers
        .iter()
        .for_each(|n| assert_shape(n, r"\d{4}-\d{3} \d{7}"));
    assert_eq!(numbers[0][..8], numbers[1][..8]);
}

#[test]
fn an_american_account_has_a_routing_and_account_number() {
    let d = disguised(&selection(), 42);
    assert_shape(numbers_at(&d, "7")[0], r"ABA 0\d{8} \d{10}");
}

#[test]
fn a_crypto_account_is_a_wallet_address() {
    let d = disguised(&selection(), 42);
    assert_shape(
        numbers_at(&d, "99")[0],
        "bc1q[qpzry9x8gf2tvdw0s3jn54khce6mua7l]{38}",
    );
}

// ---- Account numbers in every country -------------------------------------------------------

/// Every "*Country* Bank #N" prefix in HI-Small and the country it stands for.
const DATASET_COUNTRIES: [(&str, &str); 33] = [
    ("Australia", "Australia"),
    ("Austria", "Austria"),
    ("Belgium", "Belgium"),
    ("Brazil", "Brazil"),
    ("Canada", "Canada"),
    ("China", "China"),
    ("Croatia", "Croatia"),
    ("Crytpo", "Crypto"),
    ("Cyprus", "Cyprus"),
    ("Estonia", "Estonia"),
    ("Finland", "Finland"),
    ("France", "France"),
    ("Germany", "Germany"),
    ("Greece", "Greece"),
    ("India", "India"),
    ("Ireland", "Ireland"),
    ("Israel", "Israel"),
    ("Italy", "Italy"),
    ("Japan", "Japan"),
    ("Latvia", "Latvia"),
    ("Lithuania", "Lithuania"),
    ("Luxembourg", "Luxembourg"),
    ("Malta", "Malta"),
    ("Mexico", "Mexico"),
    ("Netherlands", "Netherlands"),
    ("Portugal", "Portugal"),
    ("Russia", "Russia"),
    ("Saudi Arabia", "Saudi Arabia"),
    ("Slovakia", "Slovakia"),
    ("Slovenia", "Slovenia"),
    ("Spain", "Spain"),
    ("Switzerland", "Switzerland"),
    ("UK", "United Kingdom"),
];

/// The synthetic selection with one extra account per dataset country, each at its own bank,
/// all paying one of C's accounts.
fn one_bank_per_country() -> Selection {
    let mut s = selection();
    let c = acct("10", "10000000C");
    for (i, (prefix, _)) in DATASET_COUNTRIES.iter().enumerate() {
        let bank = format!("{}", 500 + i);
        s.bank_names
            .insert(bank.clone(), format!("{prefix} Bank #{bank}"));
        s.transactions
            .push(raw(1000 + i as u64, &acct(&bank, "500000000"), &c));
    }
    s
}

/// Two spare names for every dataset country.
fn every_country_names() -> BankNames {
    names_with(|n| {
        for (_, country) in DATASET_COUNTRIES {
            let list = n.by_country.entry(country.into()).or_default();
            list.extend((0..2).map(|k| format!("{country} Test Bank {k}")));
        }
    })
}

fn number_in(d: &Disguise, country: &str) -> String {
    let bank = d
        .bank_countries
        .iter()
        .find(|(b, c)| c.as_str() == country && b.len() == 3 && b.starts_with('5'))
        .map(|(b, _)| b.clone())
        .unwrap_or_else(|| panic!("no test bank in {country}"));
    numbers_at(d, &bank)[0].to_string()
}

#[test]
fn iban_countries_give_valid_ibans_of_their_country() {
    let d = disguise(&one_bank_per_country(), 42, &every_country_names()).unwrap();
    let iban_codes = [
        ("Austria", "AT"),
        ("Belgium", "BE"),
        ("Croatia", "HR"),
        ("Cyprus", "CY"),
        ("Estonia", "EE"),
        ("Finland", "FI"),
        ("France", "FR"),
        ("Germany", "DE"),
        ("Greece", "GR"),
        ("Ireland", "IE"),
        ("Israel", "IL"),
        ("Italy", "IT"),
        ("Latvia", "LV"),
        ("Lithuania", "LT"),
        ("Luxembourg", "LU"),
        ("Malta", "MT"),
        ("Netherlands", "NL"),
        ("Portugal", "PT"),
        ("Saudi Arabia", "SA"),
        ("Slovakia", "SK"),
        ("Slovenia", "SI"),
        ("Spain", "ES"),
        ("Switzerland", "CH"),
    ];
    for (country, code) in iban_codes {
        let number = number_in(&d, country);
        let iban: Iban = number
            .parse()
            .unwrap_or_else(|e| panic!("{country}: {number:?} isn't a valid IBAN: {e:?}"));
        assert_eq!(iban.country_code(), code, "{country}");
        assert_eq!(
            number,
            iban.to_string(),
            "{country}: printed in groups of four"
        );
    }
}

#[test]
fn other_countries_give_numbers_in_their_domestic_style() {
    let d = disguise(&one_bank_per_country(), 42, &every_country_names()).unwrap();
    let shapes = [
        ("United Kingdom", r"\d{2}-\d{2}-\d{2} \d{8}"),
        ("Japan", r"\d{4}-\d{3} \d{7}"),
        ("Australia", r"BSB \d{3}-\d{3} \d{8}"),
        ("Canada", r"\d{5}-\d{3} \d{7}"),
        ("India", r"IFSC [A-Z]{4}0\d{6} A/C \d{11}"),
        ("China", r"62\d{17}"),
        ("Mexico", r"\d{3} \d{3} \d{11} \d"),
        ("Brazil", r"Ag\. \d{4} C/C \d{5}-\d"),
        ("Russia", r"BIK 04\d{7} \d{20}"),
        ("Crypto", "bc1q[qpzry9x8gf2tvdw0s3jn54khce6mua7l]{38}"),
    ];
    for (country, shape) in shapes {
        assert_shape(&number_in(&d, country), shape);
    }
}

// ---- Properties -----------------------------------------------------------------------------

const POOL: [(&str, &str); 10] = [
    ("10", "10000000A"),
    ("10", "1000000X1"),
    ("11", "1100000X1"),
    ("11", "1100000X2"),
    ("220", "1000000X2"),
    ("221", "2210000X1"),
    ("221", "2210000X2"),
    ("7", "1000000X4"),
    ("98", "980000001"),
    ("99", "990000001"),
];

/// The synthetic selection with made-up visible transactions over two banks in each of the
/// UK, Germany and crypto, and one in the US.
fn selections() -> impl Strategy<Value = Selection> {
    let txn = (0..POOL.len(), 0..POOL.len());
    prop::collection::vec(txn, 1..30).prop_map(|txns| {
        let mut s = selection();
        for (bank, name) in [
            ("11", "UK Bank #11"),
            ("221", "Germany Bank #221"),
            ("98", "Crytpo Bank #98"),
        ] {
            s.bank_names.insert(bank.into(), name.into());
        }
        let pool = |i: usize| acct(POOL[i].0, POOL[i].1);
        s.transactions = txns
            .into_iter()
            .enumerate()
            .map(|(i, (from, to))| raw(100 + i as u64, &pool(from), &pool(to)))
            .collect();
        s
    })
}

fn spare_names() -> BankNames {
    names_with(|n| {
        for list in n.by_country.values_mut() {
            let first = list[0].clone();
            list.extend((1..4).map(|k| format!("{first} {k}")));
        }
    })
}

/// The part of a number its bank gives every account it holds, by country.
fn bank_part(country: &str, number: &str) -> Option<String> {
    match country {
        "United Kingdom" => Some(number[..8].to_string()),
        "Germany" => Some(
            number
                .parse::<Iban>()
                .unwrap()
                .bank_identifier()?
                .to_string(),
        ),
        "United States" => Some(number[..13].to_string()),
        _ => None,
    }
}

proptest! {
    #[test]
    fn names_and_numbers_are_one_to_one(s in selections(), seed: u64) {
        let d = disguise(&s, seed, &spare_names()).unwrap();
        let names: BTreeSet<&String> = d.bank_names.values().collect();
        prop_assert_eq!(names.len(), d.bank_names.len());
        let numbers: BTreeSet<&String> = d.account_numbers.values().collect();
        prop_assert_eq!(numbers.len(), d.account_numbers.len());
        prop_assert_eq!(d.bank_names.keys().collect::<Vec<_>>(), d.banks.keys().collect::<Vec<_>>());
    }

    #[test]
    fn accounts_share_a_bank_part_exactly_when_they_share_a_bank(s in selections(), seed: u64) {
        let d = disguise(&s, seed, &spare_names()).unwrap();
        let parts: Vec<(&DatasetAccount, String)> = d
            .account_numbers
            .iter()
            .filter_map(|(a, n)| Some((a, bank_part(&d.bank_countries[&a.bank], n)?)))
            .collect();
        for (a, pa) in &parts {
            for (b, pb) in &parts {
                let same_country = d.bank_countries[&a.bank] == d.bank_countries[&b.bank];
                if same_country {
                    prop_assert_eq!(a.bank == b.bank, pa == pb, "{:?} {} / {:?} {}", a, pa, b, pb);
                }
            }
        }
    }

    #[test]
    fn two_crypto_banks_both_get_addresses(seed: u64) {
        let mut s = selection();
        s.bank_names.insert("98".into(), "Crytpo Bank #98".into());
        s.transactions.push(raw(100, &acct("98", "980000001"), &acct("10", "10000000C")));
        let d = disguise(&s, seed, &spare_names()).unwrap();
        prop_assert_ne!(numbers_at(&d, "98"), numbers_at(&d, "99"));
    }

    /// Names are drawn without looking at who holds what: the same banks get the same names
    /// whoever the launderer is and whichever client holds which account.
    #[test]
    fn bank_names_ignore_roles(s in selections(), seed: u64) {
        let mut other = s.clone();
        other.launderer = ClientId::new("A");
        let accounts: Vec<_> = other.client_accounts.values().cloned().collect();
        let letters: Vec<_> = other.client_accounts.keys().cloned().collect();
        other.client_accounts = letters.into_iter().zip(accounts.into_iter().rev()).collect();
        for t in other.transactions.iter_mut().chain(&mut other.hidden_hops) {
            t.laundering = !t.laundering;
        }
        let names = spare_names();
        prop_assert_eq!(
            disguise(&s, seed, &names).unwrap().bank_names,
            disguise(&other, seed, &names).unwrap().bank_names
        );
    }

    /// Scenario lint refuses any word of nine hex digits starting "80", the dataset's account
    /// ID style (DESIGN.md §5.3), so no generated number may contain one.
    #[test]
    fn no_number_looks_like_a_dataset_account_id(seed: u64) {
        let d = disguise(&one_bank_per_country(), seed, &every_country_names()).unwrap();
        for number in d.account_numbers.values() {
            let dataset_like = number.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
                w.len() == 9 && w.starts_with("80") && w.chars().all(|c| c.is_ascii_hexdigit())
            });
            prop_assert!(!dataset_like, "{number:?}");
        }
    }

    #[test]
    fn a_different_seed_gives_different_numbers(a: u64, b: u64) {
        prop_assume!(a != b);
        let s = selection();
        prop_assert_ne!(disguised(&s, a).account_numbers, disguised(&s, b).account_numbers);
    }
}
