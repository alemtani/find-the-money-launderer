"""Client-level (entity @ bank) views of the enriched transactions, for the spike."""
import numpy as np
import pandas as pd

N_DAYS = 10  # core activity window; see FINDINGS (days 11-18 are a sparse tail)


def legs(e: pd.DataFrame) -> pd.DataFrame:
    """One row per (client, transaction). A client is entity@bank. Internal moves count once."""
    base = ["txn_id", "timestamp", "day", "usd", "amount_paid", "payment_currency",
            "receiving_currency", "payment_format", "is_laundering"]
    out = e[base].assign(entity=e.from_entity, bank=e.from_bank_id, acct=e.from_acct,
                         cp_acct=e.to_acct, cp_entity=e.to_entity, cp_bank=e.to_bank_id, dir="out")
    inn = e[base].assign(entity=e.to_entity, bank=e.to_bank_id, acct=e.to_acct,
                         cp_acct=e.from_acct, cp_entity=e.from_entity, cp_bank=e.from_bank_id, dir="in")
    internal = (e.from_entity == e.to_entity) & (e.from_bank_id == e.to_bank_id)
    out.loc[internal.values, "dir"] = "self"
    l = pd.concat([out, inn[~internal.values]], ignore_index=True)
    l["client"] = l.entity + "@" + l.bank
    return l


def client_stats(l: pd.DataFrame, max_day: int = N_DAYS) -> pd.DataFrame:
    l = l[l.day <= max_day]
    ext = l[l.dir != "self"]
    g = l.groupby("client")
    s = pd.DataFrame({
        "entity": g.entity.first(), "bank": g.bank.first(),
        "n_accts": g.acct.nunique(),
        "n_txn": g.size(),
        "active_days": g.day.nunique(),
        "vol_usd": g.usd.sum(),
        "n_labeled": g.is_laundering.sum(),
    })
    eg = ext.groupby("client")
    s["n_cp"] = eg.cp_acct.nunique()
    cash = l[l.payment_format == "Cash"]
    s["cash_usd"] = cash.groupby("client").usd.sum()
    s["cash_txn"] = cash.groupby("client").size()
    # CTR: cash-in and cash-out totaled separately per client per day; > $10,000 either way
    cd = cash[cash.dir != "self"].groupby(["client", "day", "dir"]).usd.sum().unstack("dir", fill_value=0)
    ctr = (cd > 10_000).any(axis=1).groupby(level=0).sum()
    s["ctr_days"] = ctr
    fx = (l.payment_currency.astype(str) != "US Dollar") | (l.receiving_currency.astype(str) != "US Dollar")
    s["fx_txn"] = l[fx].groupby("client").size()
    s["btc_txn"] = l[l.payment_format == "Bitcoin"].groupby("client").size()
    rnd = (l.amount_paid >= 1000) & (np.isclose(l.amount_paid % 1000, 0))
    s["round_txn"] = l[rnd].groupby("client").size()
    s["max_day_txn"] = l.groupby(["client", "day"]).size().groupby(level=0).max()
    return s.fillna(0)


def shape_stats(l: pd.DataFrame, max_day: int = N_DAYS) -> pd.DataFrame:
    """Extra per-client metrics used to pick decoys that mimic laundering shapes."""
    l = l[(l.day <= max_day) & (l.dir != "self")]
    out = l[l.dir == "out"].groupby(["client", "day"]).cp_acct.nunique().groupby(level=0).max()
    inn = l[l.dir == "in"].groupby(["client", "day"]).cp_acct.nunique().groupby(level=0).max()
    cash = l[l.payment_format == "Cash"]
    near = cash[(cash.usd >= 8000) & (cash.usd < 10000)].groupby("client").size()
    big = l[l.usd >= 1e6].groupby("client").size()
    return pd.DataFrame({"max_day_out_cp": out, "max_day_in_cp": inn,
                         "near_ctr_cash": near, "txn_over_1m": big}).fillna(0)


def novelty_stats(l: pd.DataFrame, max_day: int = N_DAYS) -> pd.DataFrame:
    """Share of a client's external txns whose (counterparty, amount) never repeats in the window.
    Innocent AMLworld activity is mostly recurring; laundering hops are mostly one-off."""
    l = l[(l.day <= max_day) & (l.dir != "self")]
    k = l.cp_acct + "|" + l.amount_paid.round(2).astype(str)
    cnt = l.assign(k=k).groupby(["client", "k"]).txn_id.transform("size")
    oneoff = (cnt == 1)
    return pd.DataFrame({"oneoff_share": oneoff.groupby(l.client).mean(),
                         "oneoff_txn": oneoff.groupby(l.client).sum()})
