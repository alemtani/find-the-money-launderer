"""Shared loaders for the tech spike. Caches parsed data as parquet under data/interim/."""
from pathlib import Path
import re
import pandas as pd

ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT / "data" / "raw"
INTERIM = ROOT / "data" / "interim"

TRANS_COLS = ["timestamp", "from_bank", "from_acct", "to_bank", "to_acct",
              "amount_received", "receiving_currency", "amount_paid",
              "payment_currency", "payment_format", "is_laundering"]


def load_trans() -> pd.DataFrame:
    p = INTERIM / "trans.parquet"
    if p.exists():
        return pd.read_parquet(p)
    INTERIM.mkdir(parents=True, exist_ok=True)
    df = pd.read_csv(RAW / "HI-Small_Trans.csv", header=0, names=TRANS_COLS,
                     dtype={"from_bank": str, "to_bank": str, "from_acct": str, "to_acct": str})
    df["timestamp"] = pd.to_datetime(df["timestamp"], format="%Y/%m/%d %H:%M")
    for c in ["receiving_currency", "payment_currency", "payment_format"]:
        df[c] = df[c].astype("category")
    df["txn_id"] = range(len(df))
    df.to_parquet(p)
    return df


def load_accounts() -> pd.DataFrame:
    p = INTERIM / "accounts.parquet"
    if p.exists():
        return pd.read_parquet(p)
    df = pd.read_csv(RAW / "HI-Small_accounts.csv", dtype=str)
    df.columns = ["bank_name", "bank_id", "acct", "entity_id", "entity_name"]
    df.to_parquet(p)
    return df


_HDR = re.compile(r"BEGIN LAUNDERING ATTEMPT - ([A-Z\-]+)(?::\s*(.*))?")


def load_patterns() -> pd.DataFrame:
    """One row per (pattern_id, transaction line) from HI-Small_Patterns.txt."""
    p = INTERIM / "patterns.parquet"
    if p.exists():
        return pd.read_parquet(p)
    rows, pid, typ, detail = [], -1, None, None
    for line in (RAW / "HI-Small_Patterns.txt").read_text().splitlines():
        line = line.strip()
        if not line:
            continue
        m = _HDR.match(line)
        if m:
            pid += 1
            typ, detail = m.group(1), (m.group(2) or "").strip()
            continue
        if line.startswith("END LAUNDERING ATTEMPT"):
            continue
        f = line.split(",")
        rows.append([pid, typ, detail] + f[:11])
    df = pd.DataFrame(rows, columns=["pattern_id", "typology", "detail"] + TRANS_COLS)
    df["timestamp"] = pd.to_datetime(df["timestamp"], format="%Y/%m/%d %H:%M")
    for c in ["amount_received", "amount_paid"]:
        df[c] = df[c].astype(float)
    df["is_laundering"] = df["is_laundering"].astype(int)
    df.to_parquet(p)
    return df


def usd_rates(t: pd.DataFrame) -> pd.Series:
    """Units of each currency per 1 USD, from the median received/paid ratio on USD-paid cross-currency rows."""
    x = t[(t.payment_currency == "US Dollar") & (t.receiving_currency != "US Dollar")]
    r = (x.amount_received / x.amount_paid).groupby(x.receiving_currency, observed=True).median()
    r["US Dollar"] = 1.0
    return r.rename("per_usd")


def with_usd(t: pd.DataFrame, rates: pd.Series | None = None) -> pd.DataFrame:
    rates = usd_rates(t) if rates is None else rates
    t = t.copy()
    t["usd"] = t.amount_paid / t.payment_currency.astype(str).map(rates).astype(float)
    t["day"] = (t.timestamp.dt.normalize() - pd.Timestamp("2022-09-01")).dt.days + 1
    return t


def with_entities(t: pd.DataFrame, a: pd.DataFrame) -> pd.DataFrame:
    m = a.drop_duplicates("acct").set_index("acct")
    t = t.copy()
    t["from_entity"] = t.from_acct.map(m.entity_id)
    t["to_entity"] = t.to_acct.map(m.entity_id)
    t["from_bank_id"] = t.from_acct.map(m.bank_id)
    t["to_bank_id"] = t.to_acct.map(m.bank_id)
    return t


def load_enriched() -> pd.DataFrame:
    p = INTERIM / "enriched.parquet"
    if p.exists():
        return pd.read_parquet(p)
    t = with_entities(with_usd(load_trans()), load_accounts())
    t.to_parquet(p)
    return t
