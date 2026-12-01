# Find the Money Launderer

Six clients. One of them is laundering money. Catch them before the money disappears.

Find the Money Launderer is a browser game of AML investigation. Day by day you review real-looking transactions with only the view a real bank has, then decide who to report. You get two Suspicious Activity Reports. Each case builds your eye for genuine red flags and for the patterns that only look suspicious. Cases come from realistic synthetic bank data with known ground truth. After every game, a debrief shows the whole scheme, including the hops your bank never saw.

**Status:** Phase 1 (single player) in progress, step 3 of 5: design, built around scenario 28. The design (journey, state machine, Rust JSON API + React app, case selection, authorization, debrief prompt) is in `docs/DESIGN.md`, draft 3, in review (scenario drafting essentially done; drafts in `docs/scenarios/`). Tech spike done, see `spike/FINDINGS.md`.

## Setup

**1. Dataset.** Download the HI-Small files from Kaggle's [IBM Transactions for Anti Money Laundering (AML)](https://www.kaggle.com/datasets/ealtman2019/ibm-transactions-for-anti-money-laundering-aml) into `data/raw/`:

- `HI-Small_Trans.csv`
- `HI-Small_Patterns.txt`
- `HI-Small_accounts.csv`

With the [Kaggle CLI](https://github.com/Kaggle/kaggle-api) and a configured API token:

```bash
for f in HI-Small_Trans.csv HI-Small_Patterns.txt HI-Small_accounts.csv; do kaggle datasets download ealtman2019/ibm-transactions-for-anti-money-laundering-aml -f "$f" -p data/raw --unzip; done
```

`data/` is gitignored. Never commit it.

**2. Spike environment** (Python, analysis only). This needs [uv](https://docs.astral.sh/uv/):

```bash
cd spike && uv sync
```

```bash
uv run jupyter lab
```

**3. The game.** It doesn't exist yet. Cargo build and run instructions will go here.

## Layout

```
docs/PRD.md        full product design (source of truth)
docs/DECISIONS.md  defaults and rulings that refine the PRD
docs/DESIGN.md     single-player design (step 3, in progress)
docs/scenarios/    scenario drafts for review
spike/             throwaway Python analysis and notebooks (not part of the product)
data/raw/          HI-Small dataset (gitignored)
Cargo.toml         Rust workspace (crates added once the design is agreed)
```

See [docs/PRD.md](docs/PRD.md) for the full design.

## Credits

Transaction data comes from IBM's AMLworld synthetic dataset, described in E. Altman et al., ["Realistic Synthetic Financial Transactions for Anti-Money Laundering Models"](https://arxiv.org/abs/2306.16424), NeurIPS 2023 Datasets & Benchmarks. See also [IBM/AML-Data](https://github.com/IBM/AML-Data). The data is published on [Kaggle](https://www.kaggle.com/datasets/ealtman2019/ibm-transactions-for-anti-money-laundering-aml) under the [Community Data License Agreement – Sharing 1.0](https://cdla.dev/sharing-1-0/); data served by the game is shared under the same licence.
