# Find the Money Launderer

There's no LeetCode or CTF for anti-money-laundering work, so this is an attempt at one. You play a banker with six clients, and one of them is laundering money. Day by day you see every transaction that touches your clients' accounts, but nothing they do at other banks. You get two Suspicious Activity Reports to name the launderer before the money is gone. The cases come from realistic synthetic bank data with known ground truth. Each one is built to reward real red flags and to punish the usual misconceptions, such as "lots of cash means guilty." After every game, a debrief shows the whole scheme, including the hops your bank never saw.

**Status:** Phase 1 (single player) in progress, step 1 of 5: tech spike.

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
spike/             throwaway Python analysis and notebooks (not part of the product)
data/raw/          HI-Small dataset (gitignored)
Cargo.toml         Rust workspace (crates added once the design is agreed)
```

See [docs/PRD.md](docs/PRD.md) for the full design.

## Credits

Transaction data comes from IBM's AMLworld synthetic dataset, described in E. Altman et al., ["Realistic Synthetic Financial Transactions for Anti-Money Laundering Models"](https://arxiv.org/abs/2306.16424), NeurIPS 2023 Datasets & Benchmarks. See also [IBM/AML-Data](https://github.com/IBM/AML-Data).
