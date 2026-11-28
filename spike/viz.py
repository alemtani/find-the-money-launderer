"""Plot helpers for the spike. Static PNGs, light theme, reference palette from the dataviz method."""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch
import networkx as nx
import numpy as np
import pandas as pd

SERIES = ["#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17", "#6a4ce2", "#ec4647"]
TEXT, TEXT2, GRID, HIDDEN = "#191919", "#666666", "#e6e6e6", "#b3b3b3"
LAUNDER = SERIES[7]  # red reserved for laundering edges in pattern graphs
plt.rcParams.update({
    "figure.dpi": 110, "savefig.dpi": 150, "savefig.bbox": "tight", "font.size": 10,
    "axes.edgecolor": GRID, "axes.labelcolor": TEXT2, "axes.titlecolor": TEXT, "axes.titlesize": 12,
    "axes.titleweight": "bold", "axes.grid": True, "grid.color": GRID, "grid.linewidth": 0.8,
    "xtick.color": TEXT2, "ytick.color": TEXT2, "axes.spines.top": False, "axes.spines.right": False,
    "legend.frameon": False, "lines.linewidth": 2,
})


def short(a):
    return "••" + a[-4:]


def pattern_graph(pt, pid, my_accts, title, out, extra=None, my_label="your client"):
    """Draw one laundering pattern. Accounts of the chosen client(s) sit inside the bank boundary;
    edges touching them are visible (solid red), the rest are hidden hops (dashed grey)."""
    g = pt[pt.pattern_id == pid]
    if extra is not None:
        g = pd.concat([g, extra])
    G = nx.MultiDiGraph()
    for r in g.itertuples():
        G.add_edge(r.from_acct, r.to_acct, day=r.day, usd=r.usd)
    pos = nx.kamada_kawai_layout(nx.Graph(G))
    pos = _clear_box(pos, my_accts)
    fig, ax = plt.subplots(figsize=(9, 6.5))
    ax.grid(False); ax.set_axis_off()
    mine = [n for n in G if n in my_accts]
    if mine:
        xs = np.array([pos[n] for n in mine])
        pad = 0.12
        x0, y0 = xs.min(0) - pad; x1, y1 = xs.max(0) + pad
        ax.add_patch(FancyBboxPatch((x0, y0), x1 - x0, y1 - y0, boxstyle="round,pad=0.02",
                                    fc="#eef5fd", ec=SERIES[0], lw=1.5, ls="-", zorder=0))
        ax.text(x0, y1 + 0.03, f"Your bank: {my_label}", color=SERIES[0], fontsize=9, weight="bold")
    for u, v, d in G.edges(data=True):
        vis = u in my_accts or v in my_accts
        ax.annotate("", xy=pos[v], xytext=pos[u], zorder=1,
                    arrowprops=dict(arrowstyle="-|>", color=LAUNDER if vis else HIDDEN, lw=1.6 if vis else 1.0,
                                    ls="-" if vis else (0, (4, 3)), shrinkA=9, shrinkB=9,
                                    connectionstyle="arc3,rad=0.08"))
    for n in G:
        ax.scatter(*pos[n], s=160 if n in my_accts else 70, c=SERIES[0] if n in my_accts else "#ffffff",
                   edgecolors=SERIES[0] if n in my_accts else TEXT2, linewidths=1.5, zorder=2)
        ax.text(pos[n][0], pos[n][1] - 0.075, short(n), ha="center", fontsize=7, color=TEXT2, zorder=3)
    nvis = sum(1 for u, v in G.edges() if u in my_accts or v in my_accts)
    ax.set_title(title, loc="left")
    ax.text(0, -0.02, f"Solid red: visible to your bank ({nvis}).  Dashed grey: hidden hops at other banks "
            f"({G.number_of_edges() - nvis}).", transform=ax.transAxes, color=TEXT2, fontsize=9)
    fig.savefig(out); plt.close(fig)


def ego_graph(l, client, title, out, max_cp=40):
    """Counterparty graph of one client: edge width = number of txns; recurring vs one-off."""
    x = l[(l.client == client) & (l.dir != "self") & (l.day <= 10)]
    cnt = x.groupby(["cp_acct", "dir"]).size().reset_index(name="n").sort_values("n", ascending=False).head(max_cp)
    G = nx.DiGraph(); G.add_node("C")
    for r in cnt.itertuples():
        if r.dir == "out":
            G.add_edge("C", r.cp_acct, n=r.n)
        else:
            G.add_edge(r.cp_acct, "C", n=r.n)
    pos = nx.spring_layout(G, seed=3, k=0.6)
    pos["C"] = np.array([0, 0])
    fig, ax = plt.subplots(figsize=(5.5, 5.5)); ax.grid(False); ax.set_axis_off()
    for u, v, d in G.edges(data=True):
        rec = d["n"] > 1
        ax.annotate("", xy=pos[v], xytext=pos[u], arrowprops=dict(
            arrowstyle="-|>", color=SERIES[0] if rec else SERIES[1], lw=0.8 + min(d["n"], 10) * 0.35, shrinkA=6, shrinkB=6))
    ax.scatter(*pos["C"], s=220, c=TEXT, zorder=3)
    ax.set_title(title, loc="left", fontsize=10)
    ax.text(0, -0.04, "Blue: recurring counterparty (width = txn count).  Orange: one-off.",
            transform=ax.transAxes, color=TEXT2, fontsize=8)
    fig.savefig(out); plt.close(fig)


def _clear_box(pos, my_accts, margin=0.35):
    """Move the client's accounts to the centre and push every other node outside the bank box."""
    mine = [n for n in pos if n in my_accts]
    if not mine:
        return pos
    pos = {n: np.array(p, dtype=float) for n, p in pos.items()}
    for i, n in enumerate(mine):
        pos[n] = np.array([0.0, (i - (len(mine) - 1) / 2) * 0.25])
    for n, p in pos.items():
        if n in my_accts:
            continue
        r = np.linalg.norm(p)
        if r < margin:
            pos[n] = p / (r + 1e-9) * margin if r > 1e-6 else np.array([margin, 0.0])
    return pos
