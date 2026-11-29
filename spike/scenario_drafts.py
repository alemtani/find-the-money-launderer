"""Export draft scenarios (step 2) as JSON for review visualizations. Throwaway: the frozen scenario files are
built by the Rust extractor. Output goes to data/interim/ (gitignored) because it carries dataset rows.

Usage: cd spike && uv run python scenario_drafts.py
"""
import json
import sys

import pandas as pd

import aml_data as d
import candidates as cd

DRAFTS = [  # (slot, pattern_id, launderer client, status)
    ("fan-in", 183, "80075AF50@23", "planned"),
    ("fan-out", 211, "800A61040@9679", "planned"),
    ("gather-scatter", 28, "800BCB2F0@211", "recommended"),
    ("gather-scatter", 15, "80005FA80@12", "alternative"),
]
N = 10
OUT = d.INTERIM / "scenario_drafts.json"


def ctr_flags(tx: pd.DataFrame, accts: set) -> set:
    """txn_ids that push a client's cash-in or cash-out day total past $10,000 USD (DECISIONS.md: CTR)."""
    cash = tx[(tx.payment_format == "Cash") & ~(tx.from_acct.isin(accts) & tx.to_acct.isin(accts))]
    flagged = set()
    for direction, side in (("in", "to_acct"), ("out", "from_acct")):
        x = cash[cash[side].isin(accts)].sort_values("timestamp")
        for _, g in x.groupby("day"):
            run = g.usd.cumsum()
            over = g[run > 10_000]
            if len(over):
                flagged.add(int(over.txn_id.iloc[0]))
    return flagged


def main():
    e = d.load_enriched()
    s = pd.read_parquet(d.INTERIM / "client_stats.parquet")
    inn = pd.read_parquet(d.INTERIM / "innocent.parquet")
    raw = pd.read_parquet(d.INTERIM / "candidates_raw.parquet")
    accts_file = d.load_accounts()
    bank_name = accts_file.drop_duplicates("bank_id").set_index("bank_id").bank_name.to_dict()
    pt = cd.pattern_txns(e)
    win = e[e.day <= N]

    scenarios = []
    for slot, pid, launderer, status in DRAFTS:
        r = raw[(raw.pattern_id == pid) & (raw.client == launderer)].iloc[0]
        bank = r.bank
        dc = cd.decoy_candidates(launderer, bank, s, inn)
        six = cd.propose_six(launderer, dc, s)
        hits = cd.daily_baselines(six, launderer, pd.read_parquet(d.INTERIM / "legs.parquet"), int(r.k))
        pattern_ids = set(pt[pt.pattern_id == pid].txn_id.dropna().astype(int))
        clients = []
        for c in six:
            entity = c.split("@")[0]
            accts = set(accts_file[(accts_file.entity_id == entity) & (accts_file.bank_id == bank)].acct)
            tx = win[win.from_acct.isin(accts) | win.to_acct.isin(accts)].sort_values("timestamp")
            flags = ctr_flags(tx, accts)
            misc = [] if c == launderer else dc[dc.decoy == c].misconception.tolist()
            st = s.loc[c]
            clients.append(dict(
                id=c, entity=entity,
                entity_name=accts_file[accts_file.entity_id == entity].entity_name.iloc[0],
                role="launderer" if c == launderer else "innocent",
                misconceptions=misc,
                accounts=sorted(accts),
                stats=dict(txns=int(len(tx)), volume_usd=round(float(st.vol_usd), 2), counterparties=int(st.n_cp),
                           cash_usd=round(float(st.cash_usd), 2), ctr_days=int(st.ctr_days),
                           foreign_txns=int(st.fx_txn), oneoff_txns=int(st.oneoff_txn),
                           near_ctr_cash=int(st.near_ctr_cash), labeled=int(tx.is_laundering.sum())),
                txns=[dict(
                    id=int(t.txn_id), ts=t.timestamp.strftime("%H:%M"), day=int(t.day),
                    from_bank=t.from_bank_id, from_acct=t.from_acct, to_bank=t.to_bank_id, to_acct=t.to_acct,
                    paid=round(float(t.amount_paid), 2), paid_cur=str(t.payment_currency),
                    recv=round(float(t.amount_received), 2), recv_cur=str(t.receiving_currency),
                    fmt=str(t.payment_format), usd=round(float(t.usd), 2),
                    laundering=int(t.is_laundering), in_pattern=int(t.txn_id) in pattern_ids,
                    ctr=int(t.txn_id) in flags,
                ) for t in tx.itertuples()],
            ))
        whole = pt[pt.pattern_id == pid]
        banks = set(whole.from_bank_id) | set(whole.to_bank_id)
        for c in clients:
            for t in c["txns"]:
                banks |= {t["from_bank"], t["to_bank"]}
        scenarios.append(dict(
            slot=slot, status=status, pattern_id=pid, typology=r.typology, bank_id=bank,
            bank_name=bank_name.get(bank, bank), N=N, k=int(r.k), suspicion_day=int(r.suspicion_day),
            visible_before_k=int(r.visible_before_k), pattern_days=r.pattern_days,
            visibility=float(r.visibility),
            baseline_hits={k: v for k, v in hits.items()},
            pattern_txns_total=int(len(whole)),
            pattern_txns_after_window=int((whole.day > N).sum()),
            clients=clients,
            bank_names={b: bank_name.get(b, f"Bank {b}") for b in banks if isinstance(b, str)},
        ))
    OUT.write_text(json.dumps(dict(scenarios=scenarios), separators=(",", ":")))
    print(f"wrote {OUT} ({OUT.stat().st_size / 1e3:.0f} KB)", file=sys.stderr)


if __name__ == "__main__":
    main()
