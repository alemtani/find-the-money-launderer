# %% [markdown]
# # 01: HI-Small data overview
# Check the real data against the published figures (PRD §4.1 step 1), list every currency and payment
# format, and derive the USD conversion table (step 2). Loaders live in `spike/aml_data.py`. The first run caches
# parquet copies under `data/interim/`.

# %%
import sys; sys.path.insert(0, "..")
import pandas as pd, numpy as np, matplotlib.pyplot as plt
import aml_data as d, viz
pd.set_option("display.width", 200)
t = d.load_trans(); a = d.load_accounts(); p = d.load_patterns()
t.head()

# %% [markdown]
# ## Published figures vs. actual

# %%
accts = pd.unique(pd.concat([t.from_acct, t.to_acct]))
banks = pd.unique(pd.concat([t.from_bank.str.lstrip("0"), t.to_bank.str.lstrip("0")]))
pd.DataFrame([
    ("transactions", "~5.08M", f"{len(t):,}"),
    ("labeled laundering", "~5.2K (~0.1%)", f"{t.is_laundering.sum():,} ({t.is_laundering.mean():.3%})"),
    ("accounts (in transactions)", "~515K", f"{len(accts):,}"),
    ("accounts (accounts file)", "-", f"{a.acct.nunique():,} accounts / {a.entity_id.nunique():,} entities"),
    ("banks", "~20K", f"{len(banks):,} in transactions; {a.bank_id.nunique():,} in accounts file"),
    ("date range", "Sep 1-18, 2022", f"{t.timestamp.min()} to {t.timestamp.max()}"),
    ("typologies", "8", ", ".join(sorted(p.typology.unique()))),
], columns=["figure", "published", "actual"])

# %% [markdown]
# ## Transactions per day
# Most of the data is Sep 1-10. Days 11-18 are a sparse tail made up mostly of laundering transactions.

# %%
t["day"] = (t.timestamp.dt.normalize() - pd.Timestamp("2022-09-01")).dt.days + 1
per_day = t.groupby("day").agg(txns=("txn_id", "size"), laundering=("is_laundering", "sum"))
per_day["laundering_share"] = (per_day.laundering / per_day.txns).round(4)
per_day["weekday"] = (pd.Timestamp("2022-09-01") + pd.to_timedelta(per_day.index - 1, "D")).day_name().str[:3]
per_day

# %%
fig, ax = plt.subplots(figsize=(9, 3.5))
c = [viz.SERIES[0] if dd <= 10 else viz.HIDDEN for dd in per_day.index]
ax.bar(per_day.index, per_day.txns, color=c, width=0.8)
ax.set_yscale("log"); ax.set_xlabel("day (1 = Sep 1, 2022)"); ax.set_ylabel("transactions (log)")
ax.set_xticks(per_day.index)
ax.set_title("Transactions per day: 10 core days, then a sparse tail", loc="left")
for dd in [11, 14, 18]:
    ax.annotate(f"{per_day.laundering_share[dd]:.0%} laundering", (dd, per_day.txns[dd]), textcoords="offset points",
                xytext=(0, 6), ha="center", fontsize=8, color=viz.TEXT2)
fig.savefig("../figures/01_txns_per_day.png"); plt.show()

# %% [markdown]
# ## Currencies and payment formats (is there crypto?)
# Bitcoin appears both as a currency and as a payment format. There is also a "Crytpo Bank" family of banks
# (the misspelling is in the dataset).

# %%
pd.concat([t.payment_currency.value_counts().rename("as payment currency"),
           t.receiving_currency.value_counts().rename("as receiving currency")], axis=1)

# %%
pd.crosstab(t.payment_format, t.is_laundering, margins=True).rename(columns={0: "innocent", 1: "laundering"})

# %%
print("cross-currency rows:", (t.payment_currency != t.receiving_currency).sum())
print("formats of cross-currency rows:", t[t.payment_currency != t.receiving_currency].payment_format.value_counts().to_dict())
print("Bitcoin-format rows by payment currency:", t[t.payment_format == "Bitcoin"].payment_currency.value_counts().head(4).to_dict())
print("self-transfers (same account both sides):", (t.from_acct == t.to_acct).sum(), "- mostly Reinvestment")
print("crypto banks:", a.bank_name.str.contains("Crytpo").sum(), "accounts")

# %% [markdown]
# ## USD conversion
# Each cross-currency row records both the amount paid and the amount received, so the rate is implied. The rates
# are effectively a **fixed table**: the spread within each USD pair is tiny, apart from rounding on very small
# amounts. They're not real Sep 2022 rates (EUR 0.85/USD and JPY 105/USD are closer to late 2020), but they're
# internally consistent, so the game should use the dataset's own table.

# %%
rates = d.usd_rates(t)
x = t[(t.payment_currency == "US Dollar") & (t.receiving_currency != "US Dollar")]
rr = (x.amount_received / x.amount_paid).groupby(x.receiving_currency, observed=True).agg(["count", "median", "std"])
rr["usd_per_unit"] = 1 / rr["median"]
rr.round(6)

# %%
# Consistency: non-USD pairs (A -> B) against the rate implied via USD
y = t[(t.payment_currency != t.receiving_currency) & (t.payment_currency != "US Dollar") & (t.receiving_currency != "US Dollar")]
obs = y.amount_received / y.amount_paid
imp = y.receiving_currency.astype(str).map(rates) / y.payment_currency.astype(str).map(rates)
rel = (obs / imp - 1).abs()
print(f"{len(y):,} non-USD cross rows; median relative error {rel.median():.2e}; p95 {rel.quantile(.95):.2e}; p99 {rel.quantile(.99):.2%}")
print("p99 outliers are tiny amounts:", y[rel > 0.01].amount_paid.describe()[["50%", "max"]].round(2).to_dict())
rates.to_frame().assign(usd_per_unit=lambda r: 1 / r.per_usd).to_csv("../out/usd_rates.csv")

# %% [markdown]
# ## Accounts file: entities and profile fields
# Entities can hold many accounts, sometimes at several banks. The raw names carry an entity type and a bank
# country, and every name will be replaced in the game.

# %%
print(a.entity_name.str.split(" #").str[0].value_counts().to_dict())
n = a.groupby("entity_id").acct.nunique()
print("accounts per entity:", n.value_counts().sort_index().head(8).to_dict(), "... max", n.max())
print("entities with accounts at >1 bank:", (a.groupby("entity_id").bank_id.nunique() > 1).sum())
a.bank_name.str.replace(r" #\d+", "", regex=True).value_counts().head(12)

# %%
amt = d.with_usd(t).usd
print("USD amount quantiles:", amt.quantile([.25, .5, .75, .99, .999]).round(0).to_dict(), "max", f"{amt.max():,.0f}")
print("round-thousand amounts (>= $1k):", ((t.amount_paid >= 1000) & (t.amount_paid % 1000 == 0)).sum())
