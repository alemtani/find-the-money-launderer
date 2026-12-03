//! What the bank can see on a day: released transactions, counterparties and computed facts
//! (DESIGN.md §6.5, DECISIONS.md "Contract (M0)").
//!
//! Everything here reads only `scenario.transactions` and `scenario.accounts`, never
//! `scenario.answer`, so hidden hops and their accounts can't appear.

use std::collections::HashMap;

use scenario::{
    Account, AccountId, Client, ClientId, Currency, Day, Holder, Scenario, Txn, Weekday,
};

use crate::view::{ClientDaily, CounterpartyView, DailyTotals, DayInfo, Facts, FirstSeen, TxnView};

/// The transactions of days 1 to `day`, in (day, minute, ID) order, with USD equivalents.
pub fn released(scenario: &Scenario, day: Day) -> Vec<TxnView> {
    let mut txns: Vec<&Txn> = scenario
        .transactions
        .iter()
        .filter(|t| t.day <= day)
        .collect();
    txns.sort_by(|a, b| (a.day, a.minute, &a.id).cmp(&(b.day, b.minute, &b.id)));
    txns.into_iter().map(|t| txn_view(scenario, t)).collect()
}

/// The external accounts in the transactions released through `day`, in order of first
/// appearance. Clients' accounts are never counterparties here, and hidden hops never appear.
pub fn counterparties(scenario: &Scenario, day: Day) -> Vec<CounterpartyView> {
    let mut seen: Vec<AccountId> = Vec::new();
    for account in released(scenario, day)
        .into_iter()
        .flat_map(|t| [t.from, t.to])
    {
        if !seen.contains(&account) {
            seen.push(account);
        }
    }
    seen.iter()
        .filter_map(|id| scenario.account(id))
        .filter_map(|account| counterparty_view(scenario, account))
        .collect()
}

/// The facts computed from the transactions released through `day`. Totals are summed in
/// release order, so they're the same on every run.
pub fn facts(scenario: &Scenario, day: Day) -> Facts {
    let txns = released(scenario, day);
    let owners = client_owners(scenario);
    let mut daily = Vec::new();
    let mut first_seen = Vec::new();
    for client in &scenario.clients {
        let (totals, seen) = client_facts(client, &txns, &owners, day);
        daily.push(totals);
        first_seen.extend(seen);
    }
    let days = (1..=day)
        .map(|d| DayInfo {
            day: d,
            weekday: weekday(scenario.case.day1_weekday, d),
        })
        .collect();
    Facts {
        days,
        daily,
        first_seen,
    }
}

fn txn_view(scenario: &Scenario, t: &Txn) -> TxnView {
    TxnView {
        id: t.id.clone(),
        day: t.day,
        minute: t.minute,
        from: t.from.clone(),
        to: t.to.clone(),
        amount_paid: t.amount_paid,
        currency_paid: t.currency_paid,
        amount_received: t.amount_received,
        currency_received: t.currency_received,
        usd_paid: t.amount_paid * usd_rate(scenario, t.currency_paid),
        usd_received: t.amount_received * usd_rate(scenario, t.currency_received),
        format: t.format,
        reference: t.reference.clone(),
    }
}

/// Lint guarantees a rate for every currency used (DECISIONS.md "Contract (M0)").
fn usd_rate(scenario: &Scenario, currency: Currency) -> f64 {
    scenario
        .usd_rates
        .get(&currency)
        .copied()
        .unwrap_or(f64::NAN)
}

/// An external account as the player sees it; `None` for a client's account.
fn counterparty_view(scenario: &Scenario, account: &Account) -> Option<CounterpartyView> {
    let Holder::External { name } = &account.holder else {
        return None;
    };
    let bank = scenario.banks.iter().find(|b| b.id == account.bank);
    Some(CounterpartyView {
        account: account.id.clone(),
        name: name.clone(),
        number: account.number.clone(),
        bank_name: bank.map(|b| b.name.clone()).unwrap_or_default(),
    })
}

/// Which client holds each client account.
fn client_owners(scenario: &Scenario) -> HashMap<&AccountId, &ClientId> {
    scenario
        .accounts
        .iter()
        .filter_map(|a| match &a.holder {
            Holder::Client { client, .. } => Some((&a.id, client)),
            Holder::External { .. } => None,
        })
        .collect()
}

/// One client's daily totals through `day`, and the first day each counterparty appeared for
/// them. A transaction with both sides in the client's accounts counts as neither.
fn client_facts(
    client: &Client,
    txns: &[TxnView],
    owners: &HashMap<&AccountId, &ClientId>,
    day: Day,
) -> (ClientDaily, Vec<FirstSeen>) {
    let mine = |account: &AccountId| owners.get(account) == Some(&&client.id);
    let mut totals: Vec<DailyTotals> = (1..=day).map(zero_totals).collect();
    let mut first_seen: Vec<FirstSeen> = Vec::new();
    for txn in txns.iter().filter(|t| mine(&t.from) != mine(&t.to)) {
        let entry = &mut totals[usize::from(txn.day) - 1];
        let counterparty = if mine(&txn.to) {
            entry.money_in_usd += txn.usd_received;
            &txn.from
        } else {
            entry.money_out_usd += txn.usd_paid;
            &txn.to
        };
        if !first_seen.iter().any(|f| &f.counterparty == counterparty) {
            first_seen.push(FirstSeen {
                client: client.id.clone(),
                counterparty: counterparty.clone(),
                day: txn.day,
            });
        }
    }
    accumulate_net_flow(&mut totals);
    let daily = ClientDaily {
        client: client.id.clone(),
        days: totals,
    };
    (daily, first_seen)
}

fn zero_totals(day: Day) -> DailyTotals {
    DailyTotals {
        day,
        money_in_usd: 0.0,
        money_out_usd: 0.0,
        net_flow_usd: 0.0,
    }
}

/// Net flow is money in minus money out, summed from day 1.
fn accumulate_net_flow(totals: &mut [DailyTotals]) {
    let mut net = 0.0;
    for entry in totals {
        net += entry.money_in_usd - entry.money_out_usd;
        entry.net_flow_usd = net;
    }
}

const WEEK: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

/// The weekday of `day`, counting from day 1's.
fn weekday(day1: Weekday, day: Day) -> Weekday {
    let start = WEEK.iter().position(|w| *w == day1).unwrap_or(0);
    WEEK[(start + usize::from(day) - 1) % WEEK.len()]
}
