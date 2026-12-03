//! What the bank can see on a day: released transactions, counterparties and computed facts
//! (DESIGN.md §6.5, DECISIONS.md "Contract (M0)").

use std::collections::HashMap;

use scenario::{AccountId, ClientId, Currency, Day, Holder, Scenario, Txn, Weekday};

use crate::view::{ClientDaily, CounterpartyView, DailyTotals, DayInfo, Facts, FirstSeen, TxnView};

/// The transactions of days 1 to `day`, in (day, minute, ID) order, with USD equivalents.
pub fn released(scenario: &Scenario, day: Day) -> Vec<TxnView> {
    let mut txns: Vec<&Txn> = scenario
        .transactions
        .iter()
        .filter(|t| t.day <= day)
        .collect();
    txns.sort_by(|a, b| (a.day, a.minute, &a.id).cmp(&(b.day, b.minute, &b.id)));
    txns.into_iter()
        .map(|t| TxnView {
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
        })
        .collect()
}

/// The external accounts in the transactions released through `day`, in order of first
/// appearance. Clients' accounts are never counterparties here, and hidden hops never appear.
pub fn counterparties(scenario: &Scenario, day: Day) -> Vec<CounterpartyView> {
    let mut seen: Vec<AccountId> = Vec::new();
    for txn in released(scenario, day) {
        for account in [txn.from, txn.to] {
            if !seen.contains(&account) {
                seen.push(account);
            }
        }
    }
    seen.iter()
        .filter_map(|id| scenario.account(id))
        .filter_map(|account| match &account.holder {
            Holder::External { name } => Some(CounterpartyView {
                account: account.id.clone(),
                name: name.clone(),
                number: account.number.clone(),
                bank_name: scenario
                    .banks
                    .iter()
                    .find(|b| b.id == account.bank)
                    .map(|b| b.name.clone())
                    .unwrap_or_default(),
            }),
            Holder::Client { .. } => None,
        })
        .collect()
}

/// The facts computed from the transactions released through `day`.
pub fn facts(scenario: &Scenario, day: Day) -> Facts {
    let txns = released(scenario, day);
    let owners: HashMap<&AccountId, &ClientId> = scenario
        .accounts
        .iter()
        .filter_map(|a| match &a.holder {
            Holder::Client { client, .. } => Some((&a.id, client)),
            Holder::External { .. } => None,
        })
        .collect();
    let days = (1..=day)
        .map(|d| DayInfo {
            day: d,
            weekday: weekday(scenario.case.day1_weekday, d),
        })
        .collect();
    let mut daily = Vec::new();
    let mut first_seen = Vec::new();
    for client in &scenario.clients {
        let mut totals: Vec<DailyTotals> = (1..=day)
            .map(|d| DailyTotals {
                day: d,
                money_in_usd: 0.0,
                money_out_usd: 0.0,
                net_flow_usd: 0.0,
            })
            .collect();
        for txn in &txns {
            let from_mine = owners.get(&txn.from) == Some(&&client.id);
            let to_mine = owners.get(&txn.to) == Some(&&client.id);
            if from_mine == to_mine {
                continue;
            }
            let entry = &mut totals[usize::from(txn.day) - 1];
            let counterparty = if to_mine {
                entry.money_in_usd += txn.usd_received;
                &txn.from
            } else {
                entry.money_out_usd += txn.usd_paid;
                &txn.to
            };
            if !first_seen
                .iter()
                .any(|f: &FirstSeen| f.client == client.id && &f.counterparty == counterparty)
            {
                first_seen.push(FirstSeen {
                    client: client.id.clone(),
                    counterparty: counterparty.clone(),
                    day: txn.day,
                });
            }
        }
        let mut net = 0.0;
        for entry in &mut totals {
            net += entry.money_in_usd - entry.money_out_usd;
            entry.net_flow_usd = net;
        }
        daily.push(ClientDaily {
            client: client.id.clone(),
            days: totals,
        });
    }
    Facts {
        days,
        daily,
        first_seen,
    }
}

fn usd_rate(scenario: &Scenario, currency: Currency) -> f64 {
    scenario
        .usd_rates
        .get(&currency)
        .copied()
        .unwrap_or(f64::NAN)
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

fn weekday(day1: Weekday, day: Day) -> Weekday {
    let start = WEEK.iter().position(|w| *w == day1).unwrap_or(0);
    WEEK[(start + usize::from(day) - 1) % 7]
}
