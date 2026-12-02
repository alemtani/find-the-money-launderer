//! Amount comparison and JSON round trips (DECISIONS.md "Contract (M0)": f64 with tolerance).

use proptest::prelude::*;
use scenario::money::approx_eq;
use scenario::{AccountId, Currency, PaymentFormat, Txn, TxnId};

#[test]
fn rounding_noise_is_equal() {
    assert!(approx_eq(0.1 + 0.2, 0.3));
    assert!(approx_eq(5.0, 5.0));
    assert!(approx_eq(-5.0, -5.0));
    assert!(approx_eq(0.0, 0.0));
    // 0.5 on 1e9 is a relative difference of 5e-10, inside 1e-9.
    assert!(approx_eq(1e9, 1e9 + 0.5));
    assert!(approx_eq(1e9 + 0.5, 1e9));
}

#[test]
fn real_differences_are_not_equal() {
    // One cent on £10 is far outside the tolerance.
    assert!(!approx_eq(10.0, 10.01));
    assert!(!approx_eq(10.01, 10.0));
    // 2 on 1e9 is 2e-9, outside 1e-9.
    assert!(!approx_eq(1e9, 1e9 + 2.0));
    assert!(!approx_eq(-1e9, -1e9 - 2.0));
    assert!(!approx_eq(0.0, 1e-12));
    assert!(!approx_eq(1.0, -1.0));
}

#[test]
fn the_tolerance_is_relative_to_the_larger_magnitude() {
    // |a − b| = 1e-9 × 1000 = 1e-6 on 1000: just inside when measured against 1000.000001.
    assert!(approx_eq(1000.0, 1000.0 + 0.9e-6));
    assert!(!approx_eq(1000.0, 1000.0 + 1.1e-6));
    assert!(!approx_eq(-1000.0, -1000.0 - 1.1e-6));
}

fn txn_with(amount: f64) -> Txn {
    Txn {
        id: TxnId::new("t"),
        day: 1,
        minute: 0,
        from: AccountId::new("a"),
        to: AccountId::new("b"),
        amount_paid: amount,
        currency_paid: Currency::BTC,
        amount_received: amount,
        currency_received: Currency::BTC,
        format: PaymentFormat::Bitcoin,
        reference: String::new(),
    }
}

proptest! {
    /// An amount written to a scenario file reads back bit for bit, so loading never shifts it.
    #[test]
    fn amounts_survive_a_json_round_trip_exactly(amount in 0.0f64..1e13) {
        let json = serde_json::to_string(&txn_with(amount)).unwrap();
        let back: Txn = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(back.amount_paid.to_bits(), amount.to_bits());
    }

    /// Equality is symmetric and every amount equals itself.
    #[test]
    fn approx_eq_is_reflexive_and_symmetric(a in -1e13f64..1e13, b in -1e13f64..1e13) {
        prop_assert!(approx_eq(a, a));
        prop_assert_eq!(approx_eq(a, b), approx_eq(b, a));
    }
}
