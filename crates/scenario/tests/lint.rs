//! Scenario lint, against the hand-written fixture.
//!
//! Each test breaks exactly one thing in the fixture and expects exactly that problem.
//! Expected values are read off `fixtures/scenarios/fixture/v1.json` by hand.

mod common;

use common::{fixture_path, fixture_value, txn};
use scenario::{
    AccountId, BankId, ClientId, Currency, Id, Problem, Scenario, TxnId, from_json, lint, load_file,
};
use serde_json::{Value, json};

/// The fixture after `edit` has changed its JSON. Panics if it no longer parses.
fn edited(edit: impl FnOnce(&mut Value)) -> Scenario {
    let mut v = fixture_value();
    edit(&mut v);
    from_json(&v.to_string()).expect("the edited fixture still parses")
}

/// The problems lint reports for the fixture after `edit`.
fn problems(edit: impl FnOnce(&mut Value)) -> Vec<Problem> {
    lint(&edited(edit))
}

/// Lint reports `problem` for the fixture after `edit`.
#[track_caller]
fn refused(edit: impl FnOnce(&mut Value), problem: Problem) {
    let p = problems(edit);
    assert!(p.contains(&problem), "expected {problem:?}, got {p:?}");
}

/// Lint finds nothing in the fixture after `edit`.
fn clean(edit: impl FnOnce(&mut Value)) {
    let p = problems(edit);
    assert!(p.is_empty(), "expected no problems, got {p:?}");
}

#[test]
fn the_fixture_has_no_problems() {
    assert_eq!(lint(&load_file(&fixture_path()).unwrap()), vec![]);
}

// ── Duplicate IDs ───────────────────────────────────────────────────────────────────────────

#[test]
fn duplicate_ids_are_refused() {
    refused(
        |v| v["banks"][1]["id"] = json!("bk_ours"),
        Problem::Duplicate(Id::Bank(BankId::new("bk_ours"))),
    );
    refused(
        |v| v["clients"][1]["id"] = json!("A"),
        Problem::Duplicate(Id::Client(ClientId::new("A"))),
    );
    refused(
        |v| txn(v, "t02")["id"] = json!("t01"),
        Problem::Duplicate(Id::Txn(TxnId::new("t01"))),
    );
}

#[test]
fn an_account_id_used_twice_is_refused_even_across_hidden_accounts() {
    refused(
        |v| v["accounts"][1]["id"] = json!("acc_a1"),
        Problem::Duplicate(Id::Account(AccountId::new("acc_a1"))),
    );
    refused(
        |v| v["answer"]["hidden_accounts"][0]["id"] = json!("acc_x_s2"),
        Problem::Duplicate(Id::Account(AccountId::new("acc_x_s2"))),
    );
}

// ── Dangling references ─────────────────────────────────────────────────────────────────────

#[test]
fn references_to_unknown_banks_are_refused() {
    refused(
        |v| v["case"]["bank"] = json!("bk_nope"),
        Problem::Unknown {
            referenced_by: "case".into(),
            id: Id::Bank(BankId::new("bk_nope")),
        },
    );
    refused(
        |v| v["accounts"][0]["bank"] = json!("bk_nope"),
        Problem::Unknown {
            referenced_by: "account acc_a1".into(),
            id: Id::Bank(BankId::new("bk_nope")),
        },
    );
    refused(
        |v| v["answer"]["hidden_accounts"][0]["bank"] = json!("bk_nope"),
        Problem::Unknown {
            referenced_by: "account acc_h_u1".into(),
            id: Id::Bank(BankId::new("bk_nope")),
        },
    );
}

#[test]
fn transactions_must_use_known_public_accounts() {
    refused(
        |v| txn(v, "t01")["to"] = json!("acc_nope"),
        Problem::Unknown {
            referenced_by: "transaction t01".into(),
            id: Id::Account(AccountId::new("acc_nope")),
        },
    );
    // A hidden account is for the debrief graph only. A visible transaction can't use it.
    refused(
        |v| txn(v, "t06")["from"] = json!("acc_h_u1"),
        Problem::Unknown {
            referenced_by: "transaction t06".into(),
            id: Id::Account(AccountId::new("acc_h_u1")),
        },
    );
}

#[test]
fn hidden_hops_may_use_public_and_hidden_accounts_but_not_unknown_ones() {
    // The fixture's hop goes from a hidden account to a public one, and is fine.
    clean(|_| {});
    refused(
        |v| v["answer"]["hidden_hops"][0]["to"] = json!("acc_nope"),
        Problem::Unknown {
            referenced_by: "hidden hop 1".into(),
            id: Id::Account(AccountId::new("acc_nope")),
        },
    );
}

#[test]
fn references_to_unknown_clients_are_refused() {
    refused(
        |v| v["accounts"][0]["holder"]["client"] = json!("Z"),
        Problem::Unknown {
            referenced_by: "account acc_a1".into(),
            id: Id::Client(ClientId::new("Z")),
        },
    );
    refused(
        |v| v["answer"]["launderer"] = json!("Z"),
        Problem::Unknown {
            referenced_by: "launderer".into(),
            id: Id::Client(ClientId::new("Z")),
        },
    );
    refused(
        |v| v["answer"]["decoys"][0]["client"] = json!("Z"),
        Problem::Unknown {
            referenced_by: "decoy".into(),
            id: Id::Client(ClientId::new("Z")),
        },
    );
}

#[test]
fn a_client_with_no_account_is_refused() {
    // B's only account becomes A's.
    refused(
        |v| v["accounts"][1]["holder"]["client"] = json!("A"),
        Problem::ClientWithoutAccount(ClientId::new("B")),
    );
}

#[test]
fn references_to_unknown_transactions_are_refused() {
    refused(
        |v| v["answer"]["laundering_txns"][0] = json!("t99"),
        Problem::Unknown {
            referenced_by: "laundering_txns".into(),
            id: Id::Txn(TxnId::new("t99")),
        },
    );
}

// ── Days, minutes, amounts, dates ───────────────────────────────────────────────────────────

#[test]
fn transaction_days_must_be_from_1_to_k() {
    // The fixture's k is 4, and day 4 is allowed (it holds the cash-out).
    refused(
        |v| txn(v, "t01")["day"] = json!(0),
        Problem::DayOutOfRange {
            referenced_by: "transaction t01".into(),
            day: 0,
        },
    );
    refused(
        |v| txn(v, "t37")["day"] = json!(5),
        Problem::DayOutOfRange {
            referenced_by: "transaction t37".into(),
            day: 5,
        },
    );
}

#[test]
fn hidden_hop_and_walkthrough_days_must_be_from_1_to_k() {
    refused(
        |v| v["answer"]["hidden_hops"][0]["day"] = json!(5),
        Problem::DayOutOfRange {
            referenced_by: "hidden hop 1".into(),
            day: 5,
        },
    );
    refused(
        |v| v["answer"]["walkthrough"][0]["day"] = json!(0),
        Problem::DayOutOfRange {
            referenced_by: "walkthrough".into(),
            day: 0,
        },
    );
}

#[test]
fn minutes_must_be_within_the_day() {
    clean(|v| txn(v, "t01")["minute"] = json!(1439));
    refused(
        |v| txn(v, "t01")["minute"] = json!(1440),
        Problem::MinuteOutOfRange {
            referenced_by: "transaction t01".into(),
            minute: 1440,
        },
    );
    refused(
        |v| v["answer"]["hidden_hops"][0]["minute"] = json!(1440),
        Problem::MinuteOutOfRange {
            referenced_by: "hidden hop 1".into(),
            minute: 1440,
        },
    );
}

#[test]
fn amounts_must_not_be_negative() {
    clean(|v| txn(v, "t01")["amount_paid"] = json!(0.0));
    clean(|v| txn(v, "t01")["amount_received"] = json!(0.0));
    clean(|v| v["answer"]["hidden_hops"][0]["amount_paid"] = json!(0.0));
    refused(
        |v| txn(v, "t01")["amount_paid"] = json!(-0.01),
        Problem::NegativeAmount {
            referenced_by: "transaction t01".into(),
        },
    );
    refused(
        |v| txn(v, "t01")["amount_received"] = json!(-5.0),
        Problem::NegativeAmount {
            referenced_by: "transaction t01".into(),
        },
    );
    refused(
        |v| v["answer"]["hidden_hops"][0]["amount_paid"] = json!(-1.0),
        Problem::NegativeAmount {
            referenced_by: "hidden hop 1".into(),
        },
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
        "2014-04-31", // past the end of a 30-day month
        "2014-02-29", // February 29 in a common year
        "1900-02-29", // February 29 in a century year not divisible by 400
    ];
    for bad in bad_dates {
        refused(
            |v| v["accounts"][0]["holder"]["opened"] = json!(bad),
            Problem::BadOpenDate {
                account: AccountId::new("acc_a1"),
                date: bad.into(),
            },
        );
    }
    for good in [
        "2009-01-01",
        "2021-12-31",
        "2012-02-29",
        "2000-02-29",
        "2014-04-30",
    ] {
        clean(|v| v["accounts"][0]["holder"]["opened"] = json!(good));
    }
}

// ── USD rates ───────────────────────────────────────────────────────────────────────────────

#[test]
fn every_currency_used_needs_a_positive_usd_rate() {
    // AUD is only used by E's payments to Australia.
    refused(
        |v| {
            v["usd_rates"].as_object_mut().unwrap().remove("AUD");
        },
        Problem::MissingUsdRate(Currency::AUD),
    );
    refused(
        |v| v["usd_rates"]["EUR"] = json!(0.0),
        Problem::BadUsdRate(Currency::EUR),
    );
    refused(
        |v| v["usd_rates"]["EUR"] = json!(-1.1),
        Problem::BadUsdRate(Currency::EUR),
    );
}

#[test]
fn hidden_hop_currencies_need_a_usd_rate_too() {
    refused(
        |v| v["answer"]["hidden_hops"][0]["currency_paid"] = json!("CHF"),
        Problem::MissingUsdRate(Currency::CHF),
    );
}

// ── Rules and the cash-out ──────────────────────────────────────────────────────────────────

#[test]
fn rules_must_leave_at_least_one_winning_sar_day() {
    // SAR days run from first_sar_day to k − 1. With k = 4, first_sar_day 3 still leaves day 3.
    clean(|v| v["rules"]["first_sar_day"] = json!(3));
    refused(
        |v| v["rules"]["first_sar_day"] = json!(4),
        Problem::NoWinningSarDay {
            first_sar_day: 4,
            cash_out_day: 4,
        },
    );
    refused(
        |v| v["rules"]["first_sar_day"] = json!(0),
        Problem::NoSarOnDay0,
    );
}

#[test]
fn a_game_needs_at_least_one_sar() {
    clean(|v| v["rules"]["max_sars"] = json!(1));
    refused(|v| v["rules"]["max_sars"] = json!(0), Problem::NoSars);
}

#[test]
fn the_cash_out_must_be_a_laundering_transaction() {
    // t37 is A's routine bread order on day 4.
    refused(
        |v| v["answer"]["cash_out_txn"] = json!("t37"),
        Problem::CashOutNotLaundering(TxnId::new("t37")),
    );
    refused(
        |v| v["answer"]["cash_out_txn"] = json!("t99"),
        Problem::Unknown {
            referenced_by: "cash_out_txn".into(),
            id: Id::Txn(TxnId::new("t99")),
        },
    );
}

#[test]
fn the_cash_out_must_be_on_day_k() {
    // Move k to 5: the cash-out (t36) is still on day 4.
    refused(
        |v| v["answer"]["cash_out_day"] = json!(5),
        Problem::CashOutNotOnDayK {
            txn: TxnId::new("t36"),
            day: 4,
            cash_out_day: 5,
        },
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
    refused(
        |v| v["answer"]["cash_out_txn"] = json!("t35"),
        Problem::CashOutNotLast {
            cash_out: TxnId::new("t35"),
            later: TxnId::new("t36"),
        },
    );
}

#[test]
fn the_launderer_cannot_be_a_decoy_and_decoys_are_listed_once() {
    refused(
        |v| v["answer"]["decoys"][0]["client"] = json!("C"),
        Problem::LaundererIsDecoy(ClientId::new("C")),
    );
    refused(
        |v| v["answer"]["decoys"][1]["client"] = json!("A"),
        Problem::DuplicateDecoy(ClientId::new("A")),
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

// ── Messages ────────────────────────────────────────────────────────────────────────────────

#[test]
fn id_problems_name_the_kind_of_id() {
    let unknown = |id| {
        Problem::Unknown {
            referenced_by: "case".into(),
            id,
        }
        .to_string()
    };
    assert_eq!(
        unknown(Id::Bank(BankId::new("bk_x"))),
        "case names unknown bank bk_x"
    );
    assert_eq!(
        unknown(Id::Account(AccountId::new("acc_x"))),
        "case names unknown account acc_x"
    );
    assert_eq!(
        unknown(Id::Client(ClientId::new("X"))),
        "case names unknown client X"
    );
    assert_eq!(
        Problem::Duplicate(Id::Txn(TxnId::new("t01"))).to_string(),
        "transaction t01 is used twice"
    );
}

// ── Transactions touch a client ─────────────────────────────────────────────────────────────

#[test]
fn a_transaction_between_two_external_accounts_is_refused() {
    // t01 is A paying Morning Flour Co; from Card Takings Ltd instead, it touches no client.
    refused(
        |v| txn(v, "t01")["from"] = json!("acc_x_cards"),
        Problem::TouchesNoClient(TxnId::new("t01")),
    );
}
