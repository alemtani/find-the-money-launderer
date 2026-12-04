//! HI-Small's names for currencies, payment formats and typologies (spike/FINDINGS.md §1).

use extract::hi_small::{currency, payment_format, typology};
use scenario::{Currency, PaymentFormat, Typology};

#[test]
fn every_dataset_currency_name_maps_to_its_iso_code() {
    let names = [
        ("Australian Dollar", Currency::AUD),
        ("Brazil Real", Currency::BRL),
        ("Bitcoin", Currency::BTC),
        ("Canadian Dollar", Currency::CAD),
        ("Swiss Franc", Currency::CHF),
        ("Yuan", Currency::CNY),
        ("Euro", Currency::EUR),
        ("UK Pound", Currency::GBP),
        ("Shekel", Currency::ILS),
        ("Rupee", Currency::INR),
        ("Yen", Currency::JPY),
        ("Mexican Peso", Currency::MXN),
        ("Ruble", Currency::RUB),
        ("Saudi Riyal", Currency::SAR),
        ("US Dollar", Currency::USD),
    ];
    for (name, code) in names {
        assert_eq!(currency(name), Some(code), "{name}");
    }
    assert_eq!(currency("USD"), None);
}

#[test]
fn every_dataset_payment_format_name_maps() {
    let names = [
        ("ACH", PaymentFormat::Ach),
        ("Bitcoin", PaymentFormat::Bitcoin),
        ("Cash", PaymentFormat::Cash),
        ("Cheque", PaymentFormat::Cheque),
        ("Credit Card", PaymentFormat::CreditCard),
        ("Reinvestment", PaymentFormat::Reinvestment),
        ("Wire", PaymentFormat::Wire),
    ];
    for (name, format) in names {
        assert_eq!(payment_format(name), Some(format), "{name}");
    }
    assert_eq!(payment_format("Check"), None);
}

#[test]
fn every_pattern_typology_name_maps() {
    let names = [
        ("FAN-IN", Typology::FanIn),
        ("FAN-OUT", Typology::FanOut),
        ("GATHER-SCATTER", Typology::GatherScatter),
        ("SCATTER-GATHER", Typology::ScatterGather),
        ("CYCLE", Typology::Cycle),
        ("BIPARTITE", Typology::Bipartite),
        ("STACK", Typology::Stack),
        ("RANDOM", Typology::Random),
    ];
    for (name, t) in names {
        assert_eq!(typology(name), Some(t), "{name}");
    }
    assert_eq!(typology("fan-in"), None);
}
