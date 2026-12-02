"""Export draft scenarios (step 2) as JSON for review visualizations. Throwaway: the frozen scenario files are
built by the Rust extractor. Output goes to data/interim/ (gitignored) because it carries dataset rows.

Usage: cd spike && uv run python scenario_drafts.py
"""
import json
import sys

import pandas as pd

import aml_data as d
import candidates as cd

DRAFTS = [  # (slot, pattern_id, launderer, decoys, status). Sets per the admin repository's drafts/*.md and DECISIONS.md.
    ("fan-in", 183, "80075AF50@23",
     ["800754130@23", "80060C420@23", "80098DAD0@23", "80062E840@23", "80062CD40@23"], "draft"),
    ("fan-out", 211, "800A61040@9679",  # 800A60A40 (USD payer) replaces 800A5D9E0 (near-$10k cash)
     ["800A5DAA0@9679", "800A61C40@9679", "800A403A0@9679", "800A60A40@9679", "800A7D920@9679"], "draft"),
    ("gather-scatter", 28, "800BCB2F0@211",
     ["800BC71B0@211", "800BBEEE0@211", "800BF7B00@211", "800CBB820@211", "800BC6790@211"], "draft"),
]
N = 10
FIRST_SAR_DAY = 2
BASELINES = {"highest volume": "vol_usd", "most cash": "cash_usd", "most unique counterparties": "n_cp",
             "most foreign currency": "fx_home", "most one-off counterparties": "oneoff_txn"}


def home_currency(l: pd.DataFrame, six) -> str:
    return l[l.client.isin(six) & (l.day <= N)].payment_currency.astype(str).mode().iloc[0]


def daily_baselines(six, launderer, l, k, home):
    """Current rules (DECISIONS.md): no CTR baseline; foreign = not the bank's home currency; SARs from day 2.
    For each SAR day d in [FIRST_SAR_DAY, k-1], does a baseline using days 1..d pick the launderer (ties count)?"""
    from clients import client_stats, novelty_stats
    sub = l[l.client.isin(six)]
    hits = {}
    for dday in range(FIRST_SAR_DAY, k):
        x = sub[sub.day <= dday]
        st = client_stats(x, max_day=dday).join(novelty_stats(x, max_day=dday)).reindex(six).fillna(0)
        fx = (x.payment_currency.astype(str) != home) | (x.receiving_currency.astype(str) != home)
        st["fx_home"] = x[fx].groupby("client").size().reindex(six).fillna(0)
        for name, col in BASELINES.items():
            top = st[col].max()
            if top > 0 and st.loc[launderer, col] == top:
                hits.setdefault(name, []).append(dday)
    return hits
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
    legs = pd.read_parquet(d.INTERIM / "legs.parquet")
    for slot, pid, launderer, decoys, status in DRAFTS:
        r = raw[(raw.pattern_id == pid) & (raw.client == launderer)].iloc[0]
        bank = r.bank
        dc = cd.decoy_candidates(launderer, bank, s, inn)
        six = [launderer] + decoys
        home = home_currency(legs, six)
        hits = daily_baselines(six, launderer, legs, int(r.k), home)
        print(f"{pid}: home {home}, baseline hits {hits or 'none'}", file=sys.stderr)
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
