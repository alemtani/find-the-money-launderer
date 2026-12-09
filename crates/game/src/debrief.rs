//! The debrief of an ended game (PRD §3.6, DESIGN.md §6.7): the deterministic part, built from
//! the scenario's answer key and the game's SARs. Everything hidden during play is revealed here.

use std::collections::HashSet;

use scenario::{AccountId, Holder, Scenario};

use crate::build::{sar_views, verdict};
use crate::view::{
    CashOut, DebriefView, DecoyView, FlowEdge, FlowGraph, FlowNode, FlowRole, TxnView,
};
use crate::visibility::usd_rate;
use crate::{Game, GameId, Prepared, Visible, visible};

/// The debrief of an ended game; `None` while it's playing.
pub fn build_debrief(prepared: &Prepared, game_id: &GameId, game: &Game) -> Option<DebriefView> {
    let Game::Ended {
        outcome,
        sars,
        last_day,
    } = game
    else {
        return None;
    };
    let scenario = prepared.scenario();
    let answer = &scenario.answer;
    // Every day through the cash-out, whatever day the game ended on.
    let Visible {
        transactions,
        counterparties,
        ..
    } = visible(scenario, answer.cash_out_day);
    Some(DebriefView {
        game_id: game_id.clone(),
        outcome: *outcome,
        last_day: *last_day,
        verdict: verdict(scenario, *outcome).clone(),
        launderer: answer.launderer.clone(),
        cash_out: cash_out(scenario, &transactions),
        typology: answer.typology,
        typology_text: answer.typology_text.clone(),
        launderer_text: answer.launderer_text.clone(),
        flow: flow_graph(scenario, &transactions),
        transactions,
        counterparties,
        laundering_txns: answer.laundering_txns.iter().cloned().collect(),
        walkthrough: answer.walkthrough.clone(),
        decoys: decoy_views(scenario),
        sars: sar_views(sars),
    })
}

fn decoy_views(scenario: &Scenario) -> Vec<DecoyView> {
    scenario
        .answer
        .decoys
        .iter()
        .map(|d| DecoyView {
            client: d.client.clone(),
            misconception: d.misconception.clone(),
            explanation: d.explanation.clone(),
        })
        .collect()
}

/// Lint guarantees the cash-out transaction is on day *k*, so it's in `transactions`.
fn cash_out(scenario: &Scenario, transactions: &[TxnView]) -> CashOut {
    let answer = &scenario.answer;
    let minute = transactions
        .iter()
        .find(|t| t.id == answer.cash_out_txn)
        .map_or(0, |t| t.minute);
    CashOut {
        day: answer.cash_out_day,
        minute,
        txn: answer.cash_out_txn.clone(),
    }
}

/// The laundering transactions that move money between two accounts (a conversion inside one
/// account isn't a hop), and the hops at other banks, in time order. USD on the amount paid. Nodes
/// in order of first appearance.
fn flow_graph(scenario: &Scenario, transactions: &[TxnView]) -> FlowGraph {
    let answer = &scenario.answer;
    let seen = transactions
        .iter()
        .filter(|t| answer.laundering_txns.contains(&t.id) && t.from != t.to)
        .map(|t| FlowEdge {
            from: t.from.clone(),
            to: t.to.clone(),
            day: t.day,
            minute: t.minute,
            amount_usd: t.usd_paid,
            visible: true,
        });
    let hidden = answer.hidden_hops.iter().map(|h| FlowEdge {
        from: h.from.clone(),
        to: h.to.clone(),
        day: h.day,
        minute: h.minute,
        amount_usd: h.amount_paid * usd_rate(scenario, h.currency_paid),
        visible: false,
    });
    let mut edges: Vec<FlowEdge> = seen.chain(hidden).collect();
    edges.sort_by_key(|e| (e.day, e.minute));
    let mut met = HashSet::new();
    let nodes = edges
        .iter()
        .flat_map(|e| [&e.from, &e.to])
        .filter(|account| met.insert(*account))
        .map(|account| flow_node(scenario, account))
        .collect();
    FlowGraph { nodes, edges }
}

/// A client's account is labelled with the client's name; anyone else's with the holder's.
fn flow_node(scenario: &Scenario, account: &AccountId) -> FlowNode {
    let answer = &scenario.answer;
    let hidden = answer.hidden_accounts.iter().find(|a| &a.id == account);
    let (label, role) = match hidden
        .or_else(|| scenario.account(account))
        .map(|a| &a.holder)
    {
        Some(Holder::Client { client }) => {
            let name = scenario.client(client).map(|c| c.name.clone());
            let role = if *client == answer.launderer {
                FlowRole::Launderer
            } else {
                FlowRole::Counterparty
            };
            (name.unwrap_or_else(|| client.0.clone()), role)
        }
        Some(Holder::External { name }) if hidden.is_some() => (name.clone(), FlowRole::Hidden),
        Some(Holder::External { name }) => (name.clone(), FlowRole::Counterparty),
        // Lint guarantees every account in a transaction or hop is defined.
        None => (account.0.clone(), FlowRole::Counterparty),
    };
    FlowNode {
        account: account.clone(),
        label,
        role,
    }
}
