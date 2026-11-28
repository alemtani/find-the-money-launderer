# %% [markdown]
# # 04: Visualizations
# PRD §4.1 step 5: laundering patterns with the bank boundary drawn, a multi-account launderer, a same-bank
# second participant, innocent high-activity clients for contrast, and a mock of the per-client activity dashboard.

# %%
import sys; sys.path.insert(0, "..")
import pandas as pd, numpy as np, matplotlib.pyplot as plt
import aml_data as d, candidates as cd, viz
e = d.load_enriched(); l = pd.read_parquet(d.INTERIM / "legs.parquet")
pt = cd.pattern_txns(e)
acct_of = lambda client: set(l.loc[l.client == client, "acct"])

# %% [markdown]
# ## Scatter-gather seen from the gather end's bank (pattern 127, First Bank of Springfield)
# The client is the gather end, so its bank sees all 12 inflows. The scatter half (source to the 12 intermediaries) happens entirely at other banks.

# %%
viz.pattern_graph(pt, 127, acct_of("8000F1720@701"), "Scatter-gather (pattern 127): half visible",
                  "../figures/04_pattern127_scatter_gather.png")
from IPython.display import Image; Image("../figures/04_pattern127_scatter_gather.png")

# %% [markdown]
# ## Fan-out from the hub's bank (pattern 211, Japan Bank #8)

# %%
viz.pattern_graph(pt, 211, acct_of("800A61040@9679"), "Fan-out (pattern 211): hub at your bank sees everything",
                  "../figures/04_pattern211_fan_out.png")
Image("../figures/04_pattern211_fan_out.png")

# %% [markdown]
# ## Multi-account launderer (pattern 183, Germany Bank #18)
# One entity with two accounts at the bank. Account A receives the fan-in. Account B carries routine recurring
# business and receives a laundering transfer on day 14, from another pattern after the core window. Below is the
# fan-in, followed by the client's whole day-by-day feed.

# %%
mine = acct_of("80075AF50@23")
extra = e[(e.is_laundering == 1) & (e.from_acct.isin(mine) | e.to_acct.isin(mine)) & ~e.txn_id.isin(pt[pt.pattern_id == 183].txn_id)]
viz.pattern_graph(pt, 183, mine, "Fan-in (pattern 183) into a two-account client, plus its other laundering link",
                  "../figures/04_pattern183_multi_account.png", extra=extra, my_label="one client, two accounts")
Image("../figures/04_pattern183_multi_account.png")

# %%
x = l[l.client == "80075AF50@23"].sort_values("timestamp")
fig, ax = plt.subplots(figsize=(9, 3.4))
accts = sorted(x.acct.unique())
for i, a in enumerate(accts):
    y = x[x.acct == a]
    ax.scatter(y.timestamp[y.is_laundering == 0], np.full((y.is_laundering == 0).sum(), i), s=30, c=viz.SERIES[0], label="routine" if i == 0 else None)
    ax.scatter(y.timestamp[y.is_laundering == 1], np.full((y.is_laundering == 1).sum(), i), s=60, c=viz.LAUNDER, marker="D", label="laundering" if i == 0 else None)
ax.set_yticks(range(len(accts)), [f"account {chr(65 + i)} ({viz.short(a)})" for i, a in enumerate(accts)])
ax.set_ylim(-0.6, len(accts) - 0.4); ax.legend(loc="upper right")
ax.set_title("One client, two accounts: recurring business vs. one-off laundering inflows", loc="left")
fig.savefig("../figures/04_multi_account_timeline.png"); plt.show()

# %% [markdown]
# ## A second participant at the same bank (pattern 79, National Bank of the East)
# A different entity at the same bank also touches this gather-scatter. If it's not one of the 6 clients, it shows as
# an external same-bank account. Merging it into the launderer client would be a design choice, not something the
# data does.

# %%
g79 = pt[pt.pattern_id == 79]
same_bank = set(g79.loc[g79.from_bank_id == "12", "from_acct"]) | set(g79.loc[g79.to_bank_id == "12", "to_acct"])
viz.pattern_graph(pt, 79, acct_of("800C3FEF0@12"), "Gather-scatter (pattern 79): hub at your bank",
                  "../figures/04_pattern79_gather_scatter.png")
print("accounts at bank 12 in pattern 79:", same_bank)
Image("../figures/04_pattern79_gather_scatter.png")

# %% [markdown]
# ## Contrast: innocent high-activity clients
# These are the strongest decoys at their banks. Their volume and counterparty counts are higher than the
# launderer's, but the activity is recurring.

# %%
for client, label in [("8000620C0@12", "Innocent, National Bank of the East: 80 counterparties"),
                      ("800E15120@701", "Innocent, First Bank of Springfield: 26 counterparties"),
                      ("8000F1720@701", "LAUNDERER, First Bank of Springfield (pattern 127)")]:
    viz.ego_graph(l, client, label, f"../figures/04_ego_{client.split('@')[0]}.png")
Image("../figures/04_ego_8000620C0.png")

# %%
Image("../figures/04_ego_800E15120.png")

# %%
Image("../figures/04_ego_8000F1720.png")

# %% [markdown]
# ## Dashboard mock: daily totals for the proposed 6 clients of pattern 127
# There's one column per client. Cash-in and cash-out are drawn against the dashed $10,000 CTR line, and all
# formats are drawn in a separate panel, because the scales differ by orders of magnitude and there's one axis per
# chart. Days with no activity show as zero (an empty bar on the log axis). The cash-out day is marked only here; it's hidden in the game.

# %%
s = pd.read_parquet(d.INTERIM / "client_stats.parquet"); inn = pd.read_parquet(d.INTERIM / "innocent.parquet")
six = cd.propose_six("8000F1720@701", cd.decoy_candidates("8000F1720@701", "701", s, inn), s)
days = range(1, 11)
fig, axes = plt.subplots(2, 6, figsize=(16, 5.2), sharex=True)
for j, c in enumerate(six):
    x = l[(l.client == c) & (l.day <= 10) & (l.dir != "self")]
    cash = x[x.payment_format == "Cash"].groupby(["day", "dir"]).usd.sum().unstack(fill_value=0).reindex(days, fill_value=0)
    allf = x.groupby("day").usd.sum().reindex(days, fill_value=0)
    ax = axes[0, j]
    ax.plot(days, cash.get("in", pd.Series(0, index=days)), color=viz.SERIES[0], label="cash in")
    ax.plot(days, cash.get("out", pd.Series(0, index=days)), color=viz.SERIES[1], label="cash out")
    ax.axhline(10_000, color=viz.TEXT2, ls="--", lw=1)
    ax.set_title(("LAUNDERER " if j == 0 else f"decoy {j} ") + viz.short(c.split("@")[0]), fontsize=10, loc="left")
    ax2 = axes[1, j]; ax2.bar(days, allf.where(allf > 0), color=viz.SERIES[2], width=0.7); ax2.set_yscale("log"); ax2.set_xticks([1, 5, 10])
    if j == 0:
        ax.legend(fontsize=8); ax.set_ylabel("cash USD / day"); ax2.set_ylabel("all formats USD / day")
        ax.axvline(8, color=viz.LAUNDER, lw=1); ax2.axvline(8, color=viz.LAUNDER, lw=1)
fig.suptitle("Activity dashboard mock (pattern 127 set). Red line: cash-out day k = 8 (hidden in the game)", x=0.01, ha="left", fontweight="bold")
fig.tight_layout(); fig.savefig("../figures/04_dashboard_mock_p127.png"); plt.show()
