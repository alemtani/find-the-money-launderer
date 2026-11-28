# %% [markdown]
# # 03: Candidate (bank, launderer) pairs, cash-out days, decoys, baselines
# PRD §4.1 steps 4 and 6, with the §4.2 criteria applied. Logic lives in `spike/candidates.py`.
#
# **Definitions**
# - *Client*: an entity's accounts at one bank. Visible transactions are any that touch a client account.
# - *Cash-out day k*: the day of the launderer's last visible laundering transaction in the pattern. A winning SAR
#   must be filed by day **k - 1** (see `docs/DECISIONS.md`).
# - *Suspicion day*: the day the 3rd visible laundering transaction lands. It's a rough proxy for "a careful
#   player could first reasonably suspect them."
# - *Playable*: the client has 15-400 transactions in days 1-10, so the feed is readable and there's cover activity.
# - *Innocent*: an entity with zero laundering-labeled transactions on any of its accounts, at any bank.

# %%
import sys; sys.path.insert(0, "..")
import pandas as pd
import aml_data as d, candidates as cd
pd.set_option("display.width", 220); pd.set_option("display.max_columns", 30)
e = d.load_enriched(); l = pd.read_parquet(d.INTERIM / "legs.parquet")
s = pd.read_parquet(d.INTERIM / "client_stats.parquet")
raw, inn = cd.candidates(e, l, s)
bank_name = d.load_accounts().drop_duplicates("bank_id").set_index("bank_id").bank_name

# %% [markdown]
# ## Funnel

# %%
f = raw.copy()
steps = [("all (pattern, client) pairs", f)]
f = f[(f.k >= 3) & (f.k <= 10)]; steps.append(("cash-out on day 3-10 (inside core window)", f))
f = f[f.visible_before_k >= 3]; steps.append(("3+ visible laundering txns by day k-1", f))
f = f[f.client_txn.between(15, 400)]; steps.append(("playable feed (15-400 txns)", f))
f = f[f.decoy_pool >= 20]; steps.append(("20+ playable innocent clients at the bank", f))
pd.DataFrame([(n, len(x), x.client.nunique(), x.bank.nunique(), x.typology.value_counts().to_dict()) for n, x in steps],
             columns=["step", "pairs", "clients", "banks", "typologies"])

# %% [markdown]
# ## Decoys and heuristic baselines
# For each remaining pair, pick the strongest innocent same-bank client for each misconception. Then build a
# 6-client set (the launderer plus 5 decoys, covering the PRD §6 metrics first) and check which baselines would
# still pick the launderer, using days 1-10 totals. "most one-off counterparties" is an extra baseline added because
# of the finding in 02.

# %%
rows = []
for _, r in f.iterrows():
    dc = cd.decoy_candidates(r.client, r.bank, s, inn)
    six = cd.propose_six(r.client, dc, s)
    hit = [k for k, v in cd.run_baselines(six, s, r.client).items() if v == "LAUNDERER"]
    rows.append(dict(idx=_, misconceptions_available=int(dc.decoy.notna().sum()), set_size=len(six), baselines_hit=", ".join(hit)))
f = f.join(pd.DataFrame(rows).set_index("idx"))
f["bank_name"] = f.bank.map(bank_name)
f["laundering_share_of_feed"] = (f.client_labeled / f.client_txn).round(2)
ok = f[(f.set_size == 6) & (f.baselines_hit == "")]
print(f"{len(f)} pairs -> {len(ok)} where a 6-client set beats every baseline on days 1-10 totals")
print(ok.typology.value_counts().to_dict())
cols = ["pattern_id", "typology", "bank_name", "client", "visibility", "pattern_days", "suspicion_day", "k",
        "visible_before_k", "client_txn", "laundering_share_of_feed", "decoy_pool", "misconceptions_available", "baselines_hit"]
f[cols].sort_values(["baselines_hit", "typology", "k"]).to_csv("../out/candidates.csv", index=False)
f[cols].sort_values(["baselines_hit", "typology", "k"]).head(45)

# %% [markdown]
# ## Shortlist
# Eight pairs picked for review. They span the four hub typologies, cash-out days from 4 to 10, and feeds from thin
# to busy. They include the one natural multi-account launderer (pattern 183) and one bank where a second entity
# takes part in the same pattern (pattern 79).

# %%
sl = pd.concat([f[(f.pattern_id == p) & (f.client == c)] for p, c in cd.SHORTLIST])
sl[cols]

# %% [markdown]
# ### Decoys per shortlisted pair, and day-by-day baselines
# The day-by-day check simulates a baseline that files its first SAR at the end of day *d* using only days 1..*d*,
# for every *d* < *k*. Any hit means that baseline would win, and the set has to be re-picked.

# %%
dec_rows, base_rows = [], []
for p, c in cd.SHORTLIST:
    r = sl[(sl.pattern_id == p) & (sl.client == c)].iloc[0]
    dc = cd.decoy_candidates(c, r.bank, s, inn)
    six = cd.propose_six(c, dc, s)
    for x in dc.itertuples():
        dec_rows.append(dict(pattern=p, typology=r.typology, bank=r.bank_name, misconception=x.misconception,
                             decoy=x.decoy, decoy_value=x.value, launderer_value=round(x.launderer_value, 1),
                             eligible_decoys=x.n_eligible, in_proposed_set=x.decoy in six))
    hits = cd.daily_baselines(six, c, l, int(r.k))
    base_rows.append(dict(pattern=p, typology=r.typology, bank=r.bank_name, k=int(r.k), proposed_set=", ".join(six[1:]),
                          daily_baseline_hits="; ".join(f"{k} on day {v}" for k, v in hits.items()) or "none"))
dec = pd.DataFrame(dec_rows); dec.to_csv("../out/shortlist_decoys.csv", index=False)
base = pd.DataFrame(base_rows); base.to_csv("../out/shortlist_baselines.csv", index=False)
base

# %%
dec[dec.decoy.notna()].groupby("misconception").pattern.nunique().rename("shortlisted pairs with a decoy available")

# %%
dec[dec.pattern == 183]
