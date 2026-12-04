//! The M1 debrief stub on the fixture (DECISIONS.md: "M1's debrief endpoint returns a
//! `DebriefStub`"). Expected values are from `fixtures/scenarios/fixture/EXPECTED.md` ("Setup":
//! the launderer is C; "The state machine on the fixture") and the verdict lines in `v1.json`,
//! read by hand.

mod common;

use common::{fixture, prepared};
use game::view::{DebriefStub, SarView};
use game::{Action, GameId, Outcome, SarResult, build_debrief_stub, replay};
use scenario::{ClientId, Day, VerdictLine};

fn end_day() -> Action {
    Action::EndDay {}
}

fn sar(client: &str, reason: Option<&str>) -> Action {
    Action::FileSar {
        client: ClientId::new(client),
        reason: reason.map(String::from),
    }
}

fn stub(actions: &[Action]) -> Option<DebriefStub> {
    let game = replay(fixture(), actions).expect("every action is legal");
    build_debrief_stub(prepared(), &GameId::new("g1"), &game)
}

fn verdict(text: &str) -> VerdictLine {
    VerdictLine {
        text: text.into(),
        gloss: None,
    }
}

fn sar_view(index: u8, day: Day, client: &str, result: SarResult, reason: Option<&str>) -> SarView {
    SarView {
        index,
        day,
        client: ClientId::new(client),
        result,
        reason: reason.map(String::from),
    }
}

#[test]
fn there_is_no_debrief_while_the_game_is_playing() {
    assert_eq!(stub(&[]), None);
    assert_eq!(stub(&[end_day(), sar("D", None)]), None);
}

#[test]
fn a_sar_on_c_on_day_2_is_caught() {
    let reason = Some("strangers paying in once");
    assert_eq!(
        stub(&[end_day(), sar("C", reason)]),
        Some(DebriefStub {
            game_id: GameId::new("g1"),
            outcome: Outcome::Caught,
            last_day: 2,
            verdict: verdict("Nicked. [leak:verdict-caught]"),
            launderer: ClientId::new("C"),
            sars: vec![sar_view(1, 2, "C", SarResult::Launderer, reason)],
        })
    );
}

#[test]
fn two_wrong_sars_run_out_of_sars() {
    assert_eq!(
        stub(&[end_day(), sar("D", Some("burst")), sar("A", None)]),
        Some(DebriefStub {
            game_id: GameId::new("g1"),
            outcome: Outcome::OutOfSars,
            last_day: 3,
            verdict: verdict("Wrong 'un. [leak:verdict-out-of-sars]"),
            launderer: ClientId::new("C"),
            sars: vec![
                sar_view(1, 2, "D", SarResult::Innocent, Some("burst")),
                sar_view(2, 3, "A", SarResult::Innocent, None),
            ],
        })
    );
}

#[test]
fn three_end_days_and_the_money_is_gone() {
    assert_eq!(
        stub(&[end_day(), end_day(), end_day()]),
        Some(DebriefStub {
            game_id: GameId::new("g1"),
            outcome: Outcome::MoneyGone,
            last_day: 3,
            verdict: verdict("Done a runner. [leak:verdict-money-gone]"),
            launderer: ClientId::new("C"),
            sars: vec![],
        })
    );
}

#[test]
fn giving_up_on_day_1() {
    assert_eq!(
        stub(&[Action::GiveUp {}]),
        Some(DebriefStub {
            game_id: GameId::new("g1"),
            outcome: Outcome::GaveUp,
            last_day: 1,
            verdict: verdict("Fair enough. [leak:verdict-gave-up]"),
            launderer: ClientId::new("C"),
            sars: vec![],
        })
    );
}
