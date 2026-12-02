//! Loading and validating scenario files, against the hand-written fixture.
//!
//! Each rejection test breaks exactly one thing in the fixture and expects exactly that problem.
//! Expected values are read off `fixtures/scenarios/fixture/v1.json` by hand.

use std::path::{Path, PathBuf};

use scenario::{
    AccountId, BankId, ClientId, Currency, LoadError, Problem, Scenario, TxnId, Typology,
    from_json, load_file,
};
use serde_json::{Value, json};

fn fixture_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/scenarios/fixture/v1.json")
}

fn fixture_value() -> Value {
    let text = std::fs::read_to_string(fixture_path()).expect("fixture is readable");
    serde_json::from_str(&text).expect("fixture is JSON")
}

/// Load the fixture after `edit` has changed its JSON.
fn load_edited(edit: impl FnOnce(&mut Value)) -> Result<Scenario, LoadError> {
    let mut v = fixture_value();
    edit(&mut v);
    from_json(&v.to_string())
}

/// The problems reported for the fixture after `edit`. Panics if it loaded.
fn problems(edit: impl FnOnce(&mut Value)) -> Vec<Problem> {
    match load_edited(edit) {
        Err(LoadError::Invalid(problems)) => problems,
        other => panic!("expected LoadError::Invalid, got {other:?}"),
    }
}

/// Index of the transaction with this ID in the fixture's `transactions` array.
fn txn_index(v: &Value, id: &str) -> usize {
    v["transactions"]
        .as_array()
        .unwrap()
        .iter()
        .position(|t| t["id"] == id)
        .unwrap_or_else(|| panic!("no transaction {id}"))
}

fn txn<'a>(v: &'a mut Value, id: &str) -> &'a mut Value {
    let i = txn_index(v, id);
    &mut v["transactions"][i]
}

// ── The fixture itself ──────────────────────────────────────────────────────────────────────

#[test]
fn fixture_loads_with_its_hand_checked_contents() {
    let s = load_file(&fixture_path()).expect("the fixture is valid");

    assert_eq!(s.id.as_str(), "fixture");
    assert_eq!(s.version, 1);
    assert_eq!(s.clients.len(), 6);
    assert_eq!(s.accounts.len(), 25);
    assert_eq!(s.transactions.len(), 38);
    assert_eq!(s.rules.first_sar_day, 2);
    assert_eq!(s.rules.max_sars, 2);
    assert_eq!(s.answer.launderer, ClientId::new("C"));
    assert_eq!(s.answer.cash_out_day, 4);
    assert_eq!(s.answer.cash_out_txn, TxnId::new("t36"));
    assert_eq!(s.answer.laundering_txns.len(), 7);
    assert_eq!(s.answer.typology, Typology::GatherScatter);
    assert_eq!(s.answer.decoys.len(), 4);
    assert_eq!(s.usd_rates[&Currency::GBP], 1.25);
    assert_eq!(
        s.client(&ClientId::new("D")).unwrap().name,
        "Testmoor Athletic FC"
    );
}

#[test]
fn a_saved_scenario_loads_back_unchanged() {
    let s = load_file(&fixture_path()).unwrap();
    let again = from_json(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(again, s);
}

#[test]
fn a_missing_file_is_an_io_error() {
    let err = load_file(Path::new("/no/such/scenario.json")).unwrap_err();
    assert!(matches!(err, LoadError::Io { .. }), "{err:?}");
}

// ── Format version ──────────────────────────────────────────────────────────────────────────

#[test]
fn an_unknown_format_version_is_refused_before_parsing_the_rest() {
    // A future format may have different fields, so the version is checked first.
    let err = load_edited(|v| {
        v["format_version"] = json!(2);
        v["a_field_from_format_2"] = json!(true);
    })
    .unwrap_err();
    assert_eq!(err, LoadError::UnsupportedFormat(2));
}

#[test]
fn a_file_without_a_format_version_is_a_parse_error() {
    let err = load_edited(|v| {
        v.as_object_mut().unwrap().remove("format_version");
    })
    .unwrap_err();
    assert!(matches!(err, LoadError::Parse(_)), "{err:?}");
}

#[test]
fn an_unknown_field_is_a_parse_error() {
    // Catches typos in authored files, and a label smuggled onto a transaction.
    let err = load_edited(|v| txn(v, "t01")["is_laundering"] = json!(false)).unwrap_err();
    assert!(matches!(err, LoadError::Parse(_)), "{err:?}");
}

// ── Duplicate IDs ───────────────────────────────────────────────────────────────────────────

#[test]
fn duplicate_ids_are_refused() {
    assert!(
        problems(|v| v["banks"][1]["id"] = json!("bk_ours"))
            .contains(&Problem::DuplicateBank(BankId::new("bk_ours")))
    );
    assert!(
        problems(|v| v["clients"][1]["id"] = json!("A"))
            .contains(&Problem::DuplicateClient(ClientId::new("A")))
    );
    assert!(
        problems(|v| txn(v, "t02")["id"] = json!("t01"))
            .contains(&Problem::DuplicateTxn(TxnId::new("t01")))
    );
}

#[test]
fn an_account_id_used_twice_is_refused_even_across_hidden_accounts() {
    assert!(
        problems(|v| v["accounts"][1]["id"] = json!("acc_a1"))
            .contains(&Problem::DuplicateAccount(AccountId::new("acc_a1")))
    );
    assert!(
        problems(|v| v["answer"]["hidden_accounts"][0]["id"] = json!("acc_x_s2"))
            .contains(&Problem::DuplicateAccount(AccountId::new("acc_x_s2")))
    );
}

// ── Dangling references ─────────────────────────────────────────────────────────────────────

#[test]
fn references_to_unknown_banks_are_refused() {
    assert!(
        problems(|v| v["case"]["bank"] = json!("bk_nope")).contains(&Problem::UnknownBank {
            referenced_by: "case".into(),
            bank: BankId::new("bk_nope"),
        })
    );
    assert!(
        problems(|v| v["accounts"][0]["bank"] = json!("bk_nope")).contains(&Problem::UnknownBank {
            referenced_by: "account acc_a1".into(),
            bank: BankId::new("bk_nope"),
        })
    );
    assert!(
        problems(|v| v["answer"]["hidden_accounts"][0]["bank"] = json!("bk_nope")).contains(
            &Problem::UnknownBank {
                referenced_by: "account acc_h_u1".into(),
                bank: BankId::new("bk_nope"),
            }
        )
    );
}

#[test]
fn transactions_must_use_known_public_accounts() {
    assert!(
        problems(|v| txn(v, "t01")["to"] = json!("acc_nope")).contains(&Problem::UnknownAccount {
            referenced_by: "transaction t01".into(),
            account: AccountId::new("acc_nope"),
        })
    );
    // A hidden account is for the debrief graph only. A visible transaction can't use it.
    assert!(
        problems(|v| txn(v, "t06")["from"] = json!("acc_h_u1")).contains(
            &Problem::UnknownAccount {
                referenced_by: "transaction t06".into(),
                account: AccountId::new("acc_h_u1"),
            }
        )
    );
}

#[test]
fn hidden_hops_may_use_public_and_hidden_accounts_but_not_unknown_ones() {
    // The fixture's hop goes from a hidden account to a public one, and loads.
    load_file(&fixture_path()).unwrap();
    assert!(
        problems(|v| v["answer"]["hidden_hops"][0]["to"] = json!("acc_nope")).contains(
            &Problem::UnknownAccount {
                referenced_by: "hidden hop 1".into(),
                account: AccountId::new("acc_nope"),
            }
        )
    );
}

#[test]
fn references_to_unknown_clients_are_refused() {
    assert!(
        problems(|v| v["accounts"][0]["holder"]["client"] = json!("Z")).contains(
            &Problem::UnknownClient {
                referenced_by: "account acc_a1".into(),
                client: ClientId::new("Z"),
            }
        )
    );
    assert!(
        problems(|v| v["answer"]["launderer"] = json!("Z")).contains(&Problem::UnknownClient {
            referenced_by: "launderer".into(),
            client: ClientId::new("Z"),
        })
    );
    assert!(
        problems(|v| v["answer"]["decoys"][0]["client"] = json!("Z")).contains(
            &Problem::UnknownClient {
                referenced_by: "decoy".into(),
                client: ClientId::new("Z"),
            }
        )
    );
}

#[test]
fn a_client_with_no_account_is_refused() {
    // B's only account becomes A's.
    assert!(
        problems(|v| v["accounts"][1]["holder"]["client"] = json!("A"))
            .contains(&Problem::ClientWithoutAccount(ClientId::new("B")))
    );
}

#[test]
fn references_to_unknown_transactions_are_refused() {
    assert!(
        problems(|v| v["answer"]["laundering_txns"][0] = json!("t99")).contains(
            &Problem::UnknownTxn {
                referenced_by: "laundering_txns".into(),
                txn: TxnId::new("t99"),
            }
        )
    );
}

// ── Days, minutes, amounts, dates ───────────────────────────────────────────────────────────

#[test]
fn transaction_days_must_be_from_1_to_k() {
    // The fixture's k is 4, and day 4 is allowed (it holds the cash-out).
    assert!(
        problems(|v| txn(v, "t01")["day"] = json!(0)).contains(&Problem::DayOutOfRange {
            referenced_by: "transaction t01".into(),
            day: 0
        })
    );
    assert!(
        problems(|v| txn(v, "t37")["day"] = json!(5)).contains(&Problem::DayOutOfRange {
            referenced_by: "transaction t37".into(),
            day: 5
        })
    );
}

#[test]
fn hidden_hop_and_walkthrough_days_must_be_from_1_to_k() {
    assert!(
        problems(|v| v["answer"]["hidden_hops"][0]["day"] = json!(5)).contains(
            &Problem::DayOutOfRange {
                referenced_by: "hidden hop 1".into(),
                day: 5
            }
        )
    );
    assert!(
        problems(|v| v["answer"]["walkthrough"][0]["day"] = json!(0)).contains(
            &Problem::DayOutOfRange {
                referenced_by: "walkthrough".into(),
                day: 0
            }
        )
    );
}

#[test]
fn minutes_must_be_within_the_day() {
    load_edited(|v| txn(v, "t01")["minute"] = json!(1439)).expect("23:59 is a valid time");
    assert!(
        problems(|v| txn(v, "t01")["minute"] = json!(1440)).contains(&Problem::MinuteOutOfRange {
            referenced_by: "transaction t01".into(),
            minute: 1440
        })
    );
    assert!(
        problems(|v| v["answer"]["hidden_hops"][0]["minute"] = json!(1440)).contains(
            &Problem::MinuteOutOfRange {
                referenced_by: "hidden hop 1".into(),
                minute: 1440
            }
        )
    );
}

#[test]
fn amounts_must_not_be_negative() {
    load_edited(|v| txn(v, "t01")["amount_paid"] = json!(0.0)).expect("zero is allowed");
    load_edited(|v| txn(v, "t01")["amount_received"] = json!(0.0)).expect("zero is allowed");
    load_edited(|v| v["answer"]["hidden_hops"][0]["amount_paid"] = json!(0.0))
        .expect("zero is allowed");
    assert!(
        problems(|v| txn(v, "t01")["amount_paid"] = json!(-0.01)).contains(
            &Problem::NegativeAmount {
                referenced_by: "transaction t01".into()
            }
        )
    );
    assert!(
        problems(|v| txn(v, "t01")["amount_received"] = json!(-5.0)).contains(
            &Problem::NegativeAmount {
                referenced_by: "transaction t01".into()
            }
        )
    );
    assert!(
        problems(|v| v["answer"]["hidden_hops"][0]["amount_paid"] = json!(-1.0)).contains(
            &Problem::NegativeAmount {
                referenced_by: "hidden hop 1".into()
            }
        )
    );
}

#[test]
fn account_open_dates_must_be_iso_dates() {
    // Each bad date breaks exactly one part of the shape.
    let bad_dates = [
        "2014-3-11",  // too short
        "2014/03-11", // wrong first separator
        "2014-03/11", // wrong second separator
        "20a4-03-11", // year not digits
        "2014-+3-11", // month not digits (though "+3" parses as a number)
        "2014-03-+1", // day not digits
        "2014-13-01", // month too large
        "2014-00-10", // month zero
        "2014-03-32", // day too large
        "2014-03-00", // day zero
    ];
    for bad in bad_dates {
        assert!(
            problems(|v| v["accounts"][0]["holder"]["opened"] = json!(bad)).contains(
                &Problem::BadOpenDate {
                    account: AccountId::new("acc_a1"),
                    date: bad.into()
                }
            ),
            "{bad} should be refused"
        );
    }
    for good in ["2009-01-01", "2021-12-31"] {
        load_edited(|v| v["accounts"][0]["holder"]["opened"] = json!(good))
            .unwrap_or_else(|e| panic!("{good} should load: {e:?}"));
    }
}

// ── USD rates ───────────────────────────────────────────────────────────────────────────────

#[test]
fn every_currency_used_needs_a_positive_usd_rate() {
    // AUD is only used by E's payments to Australia.
    assert!(
        problems(|v| {
            v["usd_rates"].as_object_mut().unwrap().remove("AUD");
        })
        .contains(&Problem::MissingUsdRate(Currency::AUD))
    );
    assert!(
        problems(|v| v["usd_rates"]["EUR"] = json!(0.0))
            .contains(&Problem::BadUsdRate(Currency::EUR))
    );
    assert!(
        problems(|v| v["usd_rates"]["EUR"] = json!(-1.1))
            .contains(&Problem::BadUsdRate(Currency::EUR))
    );
}

#[test]
fn hidden_hop_currencies_need_a_usd_rate_too() {
    assert!(
        problems(|v| v["answer"]["hidden_hops"][0]["currency_paid"] = json!("CHF"))
            .contains(&Problem::MissingUsdRate(Currency::CHF))
    );
}

// ── Rules and the cash-out ──────────────────────────────────────────────────────────────────

#[test]
fn rules_must_leave_at_least_one_winning_sar_day() {
    // SAR days run from first_sar_day to k − 1. With k = 4, first_sar_day 3 still leaves day 3.
    load_edited(|v| v["rules"]["first_sar_day"] = json!(3)).expect("day 3 is a winning SAR day");
    assert!(
        problems(|v| v["rules"]["first_sar_day"] = json!(4)).contains(&Problem::NoWinningSarDay {
            first_sar_day: 4,
            cash_out_day: 4
        })
    );
    assert!(problems(|v| v["rules"]["first_sar_day"] = json!(0)).contains(&Problem::NoSarOnDay0));
}

#[test]
fn a_game_needs_at_least_one_sar() {
    load_edited(|v| v["rules"]["max_sars"] = json!(1)).expect("one SAR is a valid game");
    assert!(problems(|v| v["rules"]["max_sars"] = json!(0)).contains(&Problem::NoSars));
}

#[test]
fn the_cash_out_must_be_a_laundering_transaction() {
    // t37 is A's routine bread order on day 4.
    assert!(
        problems(|v| v["answer"]["cash_out_txn"] = json!("t37"))
            .contains(&Problem::CashOutNotLaundering(TxnId::new("t37")))
    );
    assert!(
        problems(|v| v["answer"]["cash_out_txn"] = json!("t99")).contains(&Problem::UnknownTxn {
            referenced_by: "cash_out_txn".into(),
            txn: TxnId::new("t99")
        })
    );
}

#[test]
fn the_cash_out_must_be_on_day_k() {
    // Move k to 5: the cash-out (t36) is still on day 4.
    assert!(
        problems(|v| v["answer"]["cash_out_day"] = json!(5)).contains(&Problem::CashOutNotOnDayK {
            txn: TxnId::new("t36"),
            day: 4,
            cash_out_day: 5
        })
    );
}

#[test]
fn the_cash_out_must_touch_the_launderers_account() {
    // Make A's day-4 bread order a laundering transaction and the cash-out.
    let p = problems(|v| {
        v["answer"]["laundering_txns"]
            .as_array_mut()
            .unwrap()
            .push(json!("t37"));
        v["answer"]["cash_out_txn"] = json!("t37");
    });
    assert!(
        p.contains(&Problem::CashOutNotLaunderers(TxnId::new("t37"))),
        "{p:?}"
    );
}

#[test]
fn the_cash_out_must_be_the_last_laundering_transaction() {
    // The day-4 conversion (t35, 00:30) is earlier than the payment out (t36, 00:40).
    assert!(
        problems(|v| v["answer"]["cash_out_txn"] = json!("t35")).contains(
            &Problem::CashOutNotLast {
                cash_out: TxnId::new("t35"),
                later: TxnId::new("t36")
            }
        )
    );
}

#[test]
fn the_launderer_cannot_be_a_decoy_and_decoys_are_listed_once() {
    assert!(
        problems(|v| v["answer"]["decoys"][0]["client"] = json!("C"))
            .contains(&Problem::LaundererIsDecoy(ClientId::new("C")))
    );
    assert!(
        problems(|v| v["answer"]["decoys"][1]["client"] = json!("A"))
            .contains(&Problem::DuplicateDecoy(ClientId::new("A")))
    );
}

#[test]
fn every_problem_is_reported_at_once() {
    let p = problems(|v| {
        v["rules"]["max_sars"] = json!(0);
        txn(v, "t01")["minute"] = json!(2000);
    });
    assert_eq!(p.len(), 2, "{p:?}");
}
