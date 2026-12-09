//! The deterministic debrief on the fixture (PRD §3.6, DESIGN.md §6.7). It carries only what the
//! debrief screen shows, with every choice made here: the launderer's transactions, their
//! counterparties, and a decoy's note on a wrong SAR about it. Expected values are from
//! `fixtures/scenarios/fixture/EXPECTED.md` ("Setup", "Released transactions", "First appearance
//! of each counterparty", "The state machine on the fixture") and the answer key, verdict lines,
//! accounts and rates in `v1.json`, read by hand.

mod common;

use common::{fixture, prepared};
use game::view::{
    CashOut, DebriefSar, DebriefView, DecoyNote, FlowEdge, FlowGraph, FlowNode, FlowRole, SarView,
    TxnView,
};
use game::{Action, GameId, Outcome, SarResult, build_debrief, replay};
use scenario::{
    AccountId, ClientId, Currency, Day, LaundererText, PaymentFormat, TxnId, Typology, VerdictLine,
    WalkthroughStep,
};

fn end_day() -> Action {
    Action::EndDay {}
}

fn sar(client: &str, reason: Option<&str>) -> Action {
    Action::FileSar {
        client: ClientId::new(client),
        reason: reason.map(String::from),
    }
}

fn debrief(actions: &[Action]) -> Option<DebriefView> {
    let game = replay(fixture(), actions).expect("every action is legal");
    build_debrief(prepared(), &GameId::new("g1"), &game)
}

fn ended(actions: &[Action]) -> DebriefView {
    debrief(actions).expect("the game has ended")
}

fn verdict(text: &str) -> VerdictLine {
    VerdictLine {
        text: text.into(),
        gloss: None,
    }
}

fn sar_view(
    index: u8,
    day: Day,
    client: &str,
    result: SarResult,
    reason: Option<&str>,
) -> DebriefSar {
    DebriefSar {
        sar: SarView {
            index,
            day,
            client: ClientId::new(client),
            result,
            reason: reason.map(String::from),
        },
        decoy: None,
    }
}

/// `sar` with its decoy's note: v1.json's misconception and explanation for that client.
fn with_note(sar: DebriefSar, misconception: &str, explanation: &str) -> DebriefSar {
    DebriefSar {
        decoy: Some(DecoyNote {
            misconception: misconception.into(),
            explanation: explanation.into(),
        }),
        ..sar
    }
}

/// What differs between endings: the outcome, last day, verdict and SARs.
fn ending(d: &DebriefView) -> (Outcome, Day, VerdictLine, Vec<DebriefSar>) {
    (d.outcome, d.last_day, d.verdict.clone(), d.sars.clone())
}

fn txn_ids(ids: &[&str]) -> Vec<TxnId> {
    ids.iter().map(|id| TxnId::new(*id)).collect()
}

// ── Endings ─────────────────────────────────────────────────────────────────────────────────

#[test]
fn there_is_no_debrief_while_the_game_is_playing() {
    assert_eq!(debrief(&[]), None);
    assert_eq!(debrief(&[end_day(), sar("D", None)]), None);
}

#[test]
fn a_sar_on_c_on_day_2_is_caught() {
    let reason = Some("strangers paying in once");
    assert_eq!(
        ending(&ended(&[end_day(), sar("C", reason)])),
        (
            Outcome::Caught,
            2,
            verdict("Nicked. [leak:verdict-caught]"),
            vec![sar_view(1, 2, "C", SarResult::Launderer, reason)],
        )
    );
}

#[test]
fn two_wrong_sars_run_out_of_sars() {
    assert_eq!(
        ending(&ended(&[
            end_day(),
            sar("D", Some("burst")),
            sar("A", None)
        ])),
        (
            Outcome::OutOfSars,
            3,
            verdict("Wrong 'un. [leak:verdict-out-of-sars]"),
            // Both are decoys, so each wrong SAR carries its note.
            vec![
                with_note(
                    sar_view(1, 2, "D", SarResult::Innocent, Some("burst")),
                    "Many senders in a day means fan-in.",
                    "One day of renewals, and the money stayed put. [leak:decoy-D]",
                ),
                with_note(
                    sar_view(2, 3, "A", SarResult::Innocent, None),
                    "Lots of cash means suspicious.",
                    "The same cash payment to the same supplier every day. [leak:decoy-A]",
                ),
            ],
        )
    );
}

/// B is innocent but no decoy: a wrong SAR on it has no note.
#[test]
fn a_wrong_sar_on_a_client_with_no_decoy_has_no_note() {
    assert_eq!(
        ending(&ended(&[end_day(), sar("B", None), end_day()])),
        (
            Outcome::MoneyGone,
            3,
            verdict("Done a runner. [leak:verdict-money-gone]"),
            vec![sar_view(1, 2, "B", SarResult::Innocent, None)],
        )
    );
}

#[test]
fn three_end_days_and_the_money_is_gone() {
    assert_eq!(
        ending(&ended(&[end_day(), end_day(), end_day()])),
        (
            Outcome::MoneyGone,
            3,
            verdict("Done a runner. [leak:verdict-money-gone]"),
            vec![],
        )
    );
}

#[test]
fn giving_up_on_day_1() {
    assert_eq!(
        ending(&ended(&[Action::GiveUp {}])),
        (
            Outcome::GaveUp,
            1,
            verdict("Fair enough. [leak:verdict-gave-up]"),
            vec![],
        )
    );
}

// ── The reveal ──────────────────────────────────────────────────────────────────────────────

#[test]
fn the_reveal_names_the_launderer_the_cash_out_and_the_typology() {
    let d = ended(&[Action::GiveUp {}]);
    assert_eq!(d.game_id, GameId::new("g1"));
    assert_eq!(d.launderer, ClientId::new("C"));
    // t36, at 00:40 on day 4.
    assert_eq!(
        d.cash_out,
        CashOut {
            day: 4,
            minute: 40,
            txn: TxnId::new("t36"),
        }
    );
    assert_eq!(d.typology, Typology::GatherScatter);
    assert_eq!(
        d.typology_text,
        "Gather-scatter: money is gathered from many unrelated senders, then scattered to \
         unrelated recipients. [leak:typology]"
    );
    assert_eq!(
        d.laundering_txns,
        txn_ids(&["t06", "t18", "t19", "t26", "t27", "t35", "t36"])
    );
}

#[test]
fn the_launderers_story_is_the_authored_text() {
    assert_eq!(
        ended(&[Action::GiveUp {}]).launderer_text,
        LaundererText {
            normal: "About £50 a day in lesson fees from one booking platform. \
                     [leak:launderer-normal]"
                .into(),
            changed: vec![
                "Days 1–2: three strangers each paid in once, from three different banks. \
                 [leak:launderer-changed]"
                    .into(),
                "Day 3: money converted to euros and paid to a new recipient abroad.".into(),
            ],
            why: "A small, steady business suddenly gathered money from strangers and sent it \
                  abroad. [leak:launderer-why]"
                .into(),
            when_visible: "Strangers paying once were visible from day 2; the payment abroad on \
                           day 3. [leak:launderer-when]"
                .into(),
        }
    );
}

// ── Every transaction, now that nothing is hidden ───────────────────────────────────────────

/// C's tab through day 4 (EXPECTED.md, "Daily totals": C's rows), even after giving up on day 1.
#[test]
fn the_launderers_transactions_run_to_the_cash_out() {
    let d = ended(&[Action::GiveUp {}]);
    let got: Vec<&str> = d
        .launderer_transactions
        .iter()
        .map(|t| t.id.0.as_str())
        .collect();
    assert_eq!(
        got,
        [
            "t05", "t06", "t17", "t18", "t19", "t26", "t27", "t30", "t35", "t36"
        ]
    );
}

#[test]
fn the_cash_out_row_carries_its_reference_and_usd_amounts() {
    let d = ended(&[Action::GiveUp {}]);
    let t36 = d.launderer_transactions.iter().find(|t| t.id.0 == "t36");
    assert_eq!(
        t36,
        Some(&TxnView {
            id: TxnId::new("t36"),
            day: 4,
            minute: 40,
            from: AccountId::new("acc_c1"),
            to: AccountId::new("acc_x_r2"),
            amount_paid: 1500.0,
            currency_paid: Currency::USD,
            amount_received: 1500.0,
            currency_received: Currency::USD,
            usd_paid: 1500.0,
            usd_received: 1500.0,
            format: PaymentFormat::Ach,
            reference: "INSTRUCTOR TRAINING [leak:day4-reference]".into(),
        })
    );
}

/// The external accounts in C's transactions, in order of first appearance (EXPECTED.md, "First
/// appearance of each counterparty": C's rows), day 4's included. C's own account isn't one.
#[test]
fn the_counterparties_are_those_of_the_launderers_transactions() {
    let d = ended(&[Action::GiveUp {}]);
    let got: Vec<&str> = d
        .counterparties
        .iter()
        .map(|c| c.account.0.as_str())
        .collect();
    assert_eq!(
        got,
        [
            "acc_x_booking",
            "acc_x_s1",
            "acc_x_s2",
            "acc_x_s3",
            "acc_x_r1",
            "acc_x_r2",
        ]
    );
    let r2 = d.counterparties.last().expect("6 counterparties");
    assert_eq!(r2.name, "Liberty Instructor Academy Test");
    assert_eq!(r2.bank_name, "Liberty Test Bank");
}

// ── The flow graph ──────────────────────────────────────────────────────────────────────────

fn node(account: &str, label: &str, role: FlowRole) -> FlowNode {
    FlowNode {
        account: AccountId::new(account),
        label: label.into(),
        role,
    }
}

fn edge(from: &str, to: &str, day: Day, minute: u16, amount_usd: f64, visible: bool) -> FlowEdge {
    FlowEdge {
        from: AccountId::new(from),
        to: AccountId::new(to),
        day,
        minute,
        amount_usd,
        visible,
    }
}

/// The laundering transactions between accounts, plus the hidden hop, in time order. `t26` and
/// `t35` are conversions inside C's own account, so they move no money between accounts and
/// aren't edges. USD at GBP 1.25 and EUR 1.1, on the amount paid.
#[test]
fn the_flow_graph_runs_from_the_senders_through_c_to_the_recipients() {
    use FlowRole::{Counterparty, Hidden, Launderer};
    assert_eq!(
        ended(&[Action::GiveUp {}]).flow,
        FlowGraph {
            nodes: vec![
                node("acc_x_s1", "A. Pennyworth", Counterparty),
                node("acc_c1", "Fixture School of Motoring", Launderer),
                node("acc_h_u1", "Upstream Holder [leak:hidden-account]", Hidden),
                node("acc_x_s2", "B. Okonkwo-Hale", Counterparty),
                node("acc_x_s3", "C. Marchetti", Counterparty),
                node("acc_x_r1", "Rhein Fahrzeuge Test GmbH", Counterparty),
                node("acc_x_r2", "Liberty Instructor Academy Test", Counterparty),
            ],
            edges: vec![
                // t06 £900, 14:00 day 1.
                edge("acc_x_s1", "acc_c1", 1, 840, 1125.0, true),
                // The hidden hop: £1,250 at 23:00 on day 1, at other banks.
                edge("acc_h_u1", "acc_x_s2", 1, 1380, 1562.5, false),
                // t18 £1,200 and t19 £700, day 2.
                edge("acc_x_s2", "acc_c1", 2, 930, 1500.0, true),
                edge("acc_x_s3", "acc_c1", 2, 970, 875.0, true),
                // t27 €2,000, day 3.
                edge("acc_c1", "acc_x_r1", 3, 545, 2200.0, true),
                // t36 $1,500, the cash-out.
                edge("acc_c1", "acc_x_r2", 4, 40, 1500.0, true),
            ],
        }
    );
}

// ── Walkthrough and decoys ──────────────────────────────────────────────────────────────────

#[test]
fn the_walkthrough_covers_days_1_to_4() {
    let step = |day: Day, text: &str| WalkthroughStep {
        day,
        text: text.into(),
    };
    assert_eq!(
        ended(&[Action::GiveUp {}]).walkthrough,
        vec![
            step(1, "Everything is new on day 1. [leak:walkthrough-1]"),
            step(
                2,
                "Two more one-off senders reach the driving school. [leak:walkthrough-2]"
            ),
            step(
                3,
                "The driving school converts to euros and pays a new recipient abroad. \
                 [leak:walkthrough-3]"
            ),
            step(
                4,
                "Cash-out: dollars go to a new recipient at 00:40. [leak:walkthrough-4]"
            ),
        ]
    );
}
