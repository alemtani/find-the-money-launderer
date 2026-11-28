"""Find (bank, launderer client, pattern) candidates and score them for playability."""
import pandas as pd
import aml_data as d
from clients import N_DAYS

METRICS = {  # PRD §6 heuristic baselines -> client_stats column
    "highest volume": "vol_usd",
    "most CTR flags": "ctr_days",
    "most cash": "cash_usd",
    "most unique counterparties": "n_cp",
    "most foreign currency": "fx_txn",
}


def pattern_txns(e: pd.DataFrame) -> pd.DataFrame:
    p = d.load_patterns()
    key = ["timestamp", "from_acct", "to_acct", "amount_paid"]
    return p[["pattern_id", "typology", "detail"] + key].merge(e, on=key, how="left")


def candidates(e, l, s, max_txn=400):
    pt = pattern_txns(e)
    labeled_entities = set(e.loc[e.is_laundering == 1, "from_entity"]) | set(e.loc[e.is_laundering == 1, "to_entity"])
    innocent = s[~s.entity.isin(labeled_entities)]
    # pattern legs: which clients touch each pattern
    pl = l[l.txn_id.isin(pt.txn_id)].merge(pt[["txn_id", "pattern_id", "typology"]], on="txn_id")
    rows = []
    for (pid, client), g in pl.groupby(["pattern_id", "client"]):
        whole = pt[pt.pattern_id == pid]
        bank = g.bank.iloc[0]
        st = s.loc[client] if client in s.index else None
        # other accounts/entities at the same bank in this pattern
        same_bank = pl[(pl.pattern_id == pid) & (pl.bank == bank)]
        vis_days = sorted(g.day.unique())
        k = int(g.day.max())
        vis_before_k = g[g.day <= k - 1].txn_id.nunique()
        cum = g.drop_duplicates("txn_id").sort_values("timestamp").day.tolist()
        s_day = cum[min(2, len(cum) - 1)]  # day the 3rd visible laundering txn lands
        pool = innocent[(innocent.bank == bank) & (innocent.n_txn <= max_txn) & (innocent.n_txn >= 5)]
        rows.append(dict(
            pattern_id=pid, typology=g.typology.iloc[0], detail=whole.detail.iloc[0], bank=bank,
            client=client, n_accts_in_pattern=g.acct.nunique(),
            other_entities_same_bank=same_bank.entity.nunique() - 1,
            pattern_txns=len(whole), visible_pattern_txns=g.txn_id.nunique(),
            visibility=g.txn_id.nunique() / len(whole),
            pattern_days=f"{int(whole.day.min())}-{int(whole.day.max())}",
            first_visible_day=int(vis_days[0]), suspicion_day=int(s_day), k=k,
            visible_before_k=vis_before_k,
            client_txn=int(st.n_txn) if st is not None else None,
            client_labeled=int(st.n_labeled) if st is not None else None,
            decoy_pool=len(pool),
        ))
    return pd.DataFrame(rows), innocent


def baseline_headroom(cand_row, s, innocent, max_txn=400):
    """For each heuristic metric: is there an innocent same-bank client that beats the launderer?"""
    pool = innocent[(innocent.bank == cand_row.bank) & (innocent.n_txn <= max_txn) & (innocent.n_txn >= 5)]
    me = s.loc[cand_row.client]
    out = {}
    for name, col in METRICS.items():
        beats = pool[pool[col] > me[col]]
        out[name] = len(beats)
    return out


MISCONCEPTIONS = [  # (misconception the decoy targets, metric column)
    ("High volume means suspicious", "vol_usd"),
    ("Triggering a CTR means suspicious", "ctr_days"),
    ("Cash just under $10k means structuring", "near_ctr_cash"),
    ("Lots of counterparties means suspicious", "n_cp"),
    ("Foreign currency means suspicious", "fx_txn"),
    ("Crypto means suspicious", "btc_txn"),
    ("Many new one-off payees means laundering", "oneoff_txn"),
    ("Many senders in one day means fan-in", "max_day_in_cp"),
    ("Many recipients in one day means fan-out", "max_day_out_cp"),
]
EXTRA_BASELINES = {"most one-off counterparties": "oneoff_txn"}


def decoy_candidates(client, bank, s, innocent, min_txn=15, max_txn=400):
    pool = s[s.index.isin(innocent.index) & (s.bank == bank) & s.n_txn.between(min_txn, max_txn)]
    me = s.loc[client]
    rows = []
    for name, col in MISCONCEPTIONS:
        beats = pool[(pool[col] > me[col]) & (pool[col] > 0)].sort_values(col, ascending=False)
        if len(beats):
            top = beats.iloc[0]
            rows.append(dict(misconception=name, metric=col, decoy=top.name, value=top[col],
                             launderer_value=me[col], n_eligible=len(beats), decoy_txn=int(top.n_txn)))
        else:
            rows.append(dict(misconception=name, metric=col, decoy=None, value=None,
                             launderer_value=me[col], n_eligible=0, decoy_txn=None))
    return pd.DataFrame(rows)


def propose_six(client, dc, s):
    """Greedy: launderer + up to 5 decoys covering the §6 baseline metrics first."""
    order = ["vol_usd", "ctr_days", "cash_usd", "n_cp", "fx_txn", "oneoff_txn", "near_ctr_cash", "btc_txn",
             "max_day_in_cp", "max_day_out_cp"]
    chosen = []
    by_metric = dc.dropna(subset=["decoy"]).set_index("metric").decoy.to_dict()
    for col in order:
        dcy = by_metric.get(col)
        if col == "cash_usd":
            dcy = by_metric.get("ctr_days")
        if dcy and dcy not in chosen:
            chosen.append(dcy)
        if len(chosen) == 5:
            break
    return [client] + chosen


def run_baselines(six, s, launderer):
    out = {}
    sub = s.loc[six]
    for name, col in {**METRICS, **EXTRA_BASELINES}.items():
        top = sub[col].idxmax()
        out[name] = "LAUNDERER" if top == launderer else "decoy"
    return out


SHORTLIST = [  # (pattern_id, client) chosen for review; see FINDINGS.md
    (19, "800095EA0@1362"),
    (183, "80075AF50@23"),
    (92, "800D0A1D0@11107"),
    (211, "800A61040@9679"),
    (93, "80037EEA0@8771"),
    (127, "8000F1720@701"),
    (143, "800999190@1267"),
    (79, "800C3FEF0@12"),
]


def daily_baselines(six, launderer, l, k):
    """For each SAR day d < k, would a baseline (using only days 1..d) pick the launderer?"""
    from clients import client_stats, shape_stats, novelty_stats
    sub = l[l.client.isin(six)]
    hits = {}
    for dday in range(1, k):
        st = client_stats(sub, max_day=dday).join(novelty_stats(sub, max_day=dday)).reindex(six).fillna(0)
        for name, col in {**METRICS, **EXTRA_BASELINES}.items():
            if st[col].max() > 0 and st[col].idxmax() == launderer:
                hits.setdefault(name, []).append(dday)
    return hits
