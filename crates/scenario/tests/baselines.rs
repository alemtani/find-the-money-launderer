//! Heuristic baselines on the fixture. Expected values are worked out by hand in
//! `fixtures/scenarios/fixture/EXPECTED.md`, "Heuristic baselines".

mod common;

use common::fixture_value;
use scenario::baselines::{Baseline, Ranking, rank, rankings};
use scenario::{ClientId, Scenario, from_json};
use serde_json::Value;

fn load(v: &Value) -> Scenario {
    from_json(&v.to_string()).unwrap()
}

fn fixture() -> Scenario {
    load(&fixture_value())
}

/// Scores for clients A to F.
fn scores(baseline: Baseline, day: u8) -> Vec<f64> {
    let r = rank(&fixture(), baseline, day);
    assert_eq!((r.baseline, r.day), (baseline, day));
    let ids: Vec<&str> = r.scores.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(ids, ["A", "B", "C", "D", "E", "F"]);
    // Rates like 1.1 aren't exact in binary; the values are hand-worked to the cent.
    r.scores
        .iter()
        .map(|(_, s)| (s * 100.0).round() / 100.0)
        .collect()
}

fn top(baseline: Baseline, day: u8) -> Vec<String> {
    let r = rank(&fixture(), baseline, day);
    r.top().iter().map(|c| c.to_string()).collect()
}

#[test]
fn volume_is_the_usd_amount_paid_sent_and_received() {
    assert_eq!(
        scores(Baseline::HighestVolume, 2),
        [2750.0, 2500.0, 3625.0, 2500.0, 2650.0, 255_000.0]
    );
    // Day 3: C's t26 counts once, at £1,800 paid (not €2,000 received); t29 counts for A and B.
    assert_eq!(
        scores(Baseline::HighestVolume, 3),
        [4150.0, 3525.0, 8137.5, 3750.0, 3975.0, 382_500.0]
    );
}

#[test]
fn cash_is_the_volume_paid_in_cash() {
    let day2 = [2500.0, 0.0, 0.0, 0.0, 0.0, 250_000.0];
    let day3 = [3750.0, 0.0, 0.0, 0.0, 0.0, 375_000.0];
    assert_eq!(scores(Baseline::MostCash, 2), day2);
    assert_eq!(scores(Baseline::MostCash, 3), day3);
}

#[test]
fn counterparties_are_other_accounts_including_other_clients() {
    let day2 = [2.0, 1.0, 4.0, 4.0, 2.0, 2.0];
    let day3 = [3.0, 3.0, 5.0, 4.0, 2.0, 2.0];
    assert_eq!(scores(Baseline::MostUniqueCounterparties, 2), day2);
    assert_eq!(scores(Baseline::MostUniqueCounterparties, 3), day3);
}

#[test]
fn foreign_counts_transactions_with_a_currency_other_than_home() {
    let day2 = [0.0, 0.0, 0.0, 0.0, 2.0, 0.0];
    let day3 = [0.0, 0.0, 2.0, 0.0, 3.0, 0.0];
    assert_eq!(scores(Baseline::MostForeignCurrency, 2), day2);
    assert_eq!(scores(Baseline::MostForeignCurrency, 3), day3);
}

/// One-off scores for clients A to F on `day`, on the fixture with `t21` paying `amount`.
fn one_off_with_t21(amount: f64, day: u8) -> Vec<f64> {
    let mut v = fixture_value();
    common::txn(&mut v, "t21")["amount_paid"] = amount.into();
    let r = rank(&load(&v), Baseline::MostOneOffCounterparties, day);
    r.scores.iter().map(|(_, s)| *s).collect()
}

#[test]
fn one_off_is_per_counterparty_and_amount_as_in_the_spike() {
    // Card takings pay A £100 on days 1 and 3 but £120 on day 2: t08 and t21 are one-offs on
    // day 2, and t21 stays one on day 3, while t08 and t33 now repeat.
    assert_eq!(one_off_with_t21(120.0, 2), [2.0, 1.0, 3.0, 4.0, 0.0, 0.0]);
    assert_eq!(one_off_with_t21(120.0, 3), [2.0, 3.0, 4.0, 4.0, 0.0, 0.0]);
    // Amounts are compared to the cent: 40p apart differ, a fraction of a penny doesn't.
    assert_eq!(one_off_with_t21(100.4, 2), [2.0, 1.0, 3.0, 4.0, 0.0, 0.0]);
    assert_eq!(one_off_with_t21(100.004, 2), [0.0, 1.0, 3.0, 4.0, 0.0, 0.0]);
}

#[test]
fn one_off_counts_transactions_whose_counterparty_and_amount_never_repeat() {
    let day2 = [0.0, 1.0, 3.0, 4.0, 0.0, 0.0];
    let day3 = [1.0, 3.0, 4.0, 4.0, 0.0, 0.0];
    assert_eq!(scores(Baseline::MostOneOffCounterparties, 2), day2);
    assert_eq!(scores(Baseline::MostOneOffCounterparties, 3), day3);
}

#[test]
fn top_is_every_client_tied_for_the_highest_score() {
    assert_eq!(top(Baseline::HighestVolume, 2), ["F"]);
    assert_eq!(top(Baseline::MostCash, 3), ["F"]);
    assert_eq!(top(Baseline::MostUniqueCounterparties, 2), ["C", "D"]);
    assert_eq!(top(Baseline::MostUniqueCounterparties, 3), ["C"]);
    assert_eq!(top(Baseline::MostForeignCurrency, 2), ["E"]);
    assert_eq!(top(Baseline::MostOneOffCounterparties, 2), ["D"]);
    assert_eq!(top(Baseline::MostOneOffCounterparties, 3), ["C", "D"]);
}

fn ranking(scores: &[(&str, f64)]) -> Ranking {
    Ranking {
        baseline: Baseline::HighestVolume,
        day: 2,
        scores: scores
            .iter()
            .map(|(c, s)| (ClientId::new(*c), *s))
            .collect(),
    }
}

#[test]
fn a_tie_is_equal_up_to_rounding() {
    let r = ranking(&[("A", 0.1 + 0.2), ("B", 0.3), ("C", 0.2999)]);
    let top: Vec<&str> = r.top().iter().map(|c| c.as_str()).collect();
    assert_eq!(top, ["A", "B"]);
}

#[test]
fn a_top_score_of_zero_picks_nobody() {
    assert!(ranking(&[("A", 0.0), ("B", 0.0)]).top().is_empty());
}

#[test]
fn rankings_cover_every_baseline_on_every_sar_day() {
    let got: Vec<(u8, Baseline)> = rankings(&fixture())
        .iter()
        .map(|r| (r.day, r.baseline))
        .collect();
    let want: Vec<(u8, Baseline)> = [2, 3]
        .into_iter()
        .flat_map(|d| Baseline::ALL.map(|b| (d, b)))
        .collect();
    assert_eq!(got, want);
    assert_eq!(
        rankings(&fixture())[0],
        rank(&fixture(), Baseline::HighestVolume, 2)
    );
}

#[test]
fn sar_days_run_from_the_first_sar_day_to_the_day_before_cash_out() {
    let mut v = fixture_value();
    v["rules"]["first_sar_day"] = 3.into();
    let days: Vec<u8> = rankings(&load(&v)).iter().map(|r| r.day).collect();
    assert_eq!(days, [3; 5]);
    v["answer"]["cash_out_day"] = 3.into();
    assert!(rankings(&load(&v)).is_empty());
}

#[test]
fn names() {
    let names = Baseline::ALL.map(Baseline::name);
    assert_eq!(
        names,
        [
            "highest volume",
            "most cash",
            "most unique counterparties",
            "most foreign currency",
            "most one-off counterparties",
        ]
    );
}
