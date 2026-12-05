# Tech spike findings (PRD §4.1)

Dataset: AMLworld **HI-Small** (`HI-Small_Trans.csv`, `HI-Small_Patterns.txt`, `HI-Small_accounts.csv`).
Notebooks are in `spike/notebooks/` (01 overview, 02 graph and patterns, 03 candidates, 04 visualizations), figures in
`spike/figures/`, and tables in `spike/out/`. Rerun them with `cd spike/notebooks && uv run jupyter nbconvert --execute --to notebook --inplace 0*.ipynb`.

## TL;DR

- **Use days 1–10 (Sep 1–10) as the game window, N ≤ 10.** Days 11–18 are a sparse tail where 55–73% of
  all transactions are laundering. Innocent clients go silent there, so any launderer active in the tail would
  be obvious.
- **Bitcoin exists**, both as a currency and as a payment format (146K rows, 2.9%), mostly through "Crytpo Bank"
  accounts (the misspelling is in the dataset). It's rare at ordinary banks, so a crypto decoy is only available for 2 of the 8 shortlisted pairs.
- **USD conversion is a fixed rate table implied by the data.** It's internally consistent, but it isn't 2022 market data.
- **Only hub typologies are playable from one bank:** fan-in, fan-out, gather-scatter, scatter-gather.
  In cycle, stack, bipartite and random, the best-placed client sees only 1–2 transactions.
- **70 candidate (bank, launderer) pairs** pass the playability filters. For 35 of them, a 6-client set exists where no
  heuristic baseline picks the launderer. Eight are shortlisted below.
- **Multi-account launderers exist naturally.** 134 clients have 2+ accounts touching laundering, and 38 of them
  have a playable feed. But no entity ever uses two of its own accounts *within one pattern*.
- **The real tell is one-off counterparties.** Innocent activity is strongly recurring (the same counterparty and
  the same amount, day after day), while laundering hops are one-off. It's the best red flag to teach, and it's
  also a heuristic that can solve scenarios by itself, so it has to be a baseline and a decoy target.

## 1. Data vs. published figures

| Figure | Published | Actual | Note |
|---|---|---|---|
| Transactions | ~5.08M | 5,078,345 | ✓ |
| Labeled laundering | ~5.2K (~0.1%) | 5,177 (0.102%) | ✓ |
| Accounts | ~515K | 515,080 in transactions; 518,573 in accounts file (166,207 entities) | ✓ |
| Banks | ~20K | **30,528** in transactions, 30,470 in accounts file | **Differs.** Bank IDs in the transactions file are zero-padded (`010` = `10`), so normalize before joining. |
| Date range | Sep 1–18, 2022 | 2022-09-01 00:00 → 2022-09-18 16:18 | ✓, but see §2 |
| Typologies | 8 | 8: 40–54 patterns each, 370 total | ✓ |
| Labeled txns in a listed pattern | — | 3,209 of 5,177 (62%) | **1,968 labeled txns belong to no pattern** (see below) |

Other facts that matter for design:

- **Columns:** `Timestamp, From Bank, Account, To Bank, Account, Amount Received, Receiving Currency, Amount Paid,
  Payment Currency, Payment Format, Is Laundering`. The two columns both named `Account` are the sender and receiver.
  Timestamps are to the minute.
- **Payment formats:** Cheque 1.86M, Credit Card 1.32M, ACH 601K, Cash 491K, Reinvestment 481K, Wire 172K, Bitcoin 146K.
- **Currencies (15):** USD, EUR, CHF, CNY, ILS, INR, GBP, JPY, RUB, BTC, CAD, AUD, MXN, SAR, BRL. Only 72K rows (1.4%)
  are cross-currency, and they're all ACH or Wire.
- **Self-transfers:** 591K rows have the same account on both sides, almost all Reinvestment.
- **Pattern hops are 100% ACH** (bar one Bitcoin). The 1,968 labeled transactions outside any pattern are the
  "placement" side: Cheque, Credit Card, Cash, ACH, and 55 Bitcoin. About a third come from 15 very large
  accounts at bank 070 ("Oasis Thrift", about 450K transactions in total).
- **Round amounts:** essentially none. Only 68 of 2.77M amounts ≥ 1,000 are exact thousands, so there's no round-number signal.
- **Amounts are extreme:** the median is $894, but a single client can move $1–3.5B in under 200 transactions. All
  formats are affected, Cash included (one decoy cashes out ~$800K a day).
- **Accounts file profile fields:** entity type is Corporation, Partnership or Sole Proprietorship (plus 6.7K
  "Country", 740 "Individual" and 67 "Direct"). Bank names carry a country ("Germany Bank #18") or a US city ("Savings
  Bank of Dallas"). Laundering rates by entity type are similar (1.2–1.4% of accounts), so entity type carries little
  signal, but every name is replaced anyway.

## 2. Days of data → N

![per day](figures/01_txns_per_day.png)

| Days | Txns per day | Laundering share |
|---|---|---|
| 1 (Thu, Sep 1) | 1.11M | 0.03% |
| 2–10 | 207K (weekends: 3, 4, 10) to 754K | 0.05–0.2% |
| 11–18 | 396 → 11 | **55–73%** |

**Recommendation:** game day = calendar day, with **N ≤ 10**, and only scenarios whose cash-out day k ≤ 10.
31% of patterns end after day 10 (116 of 370). Their hops after the cash-out day are left out of the scenario: the debrief graph ends at the cash-out (DECISIONS.md, A4b).
Weekends have about 40% of weekday volume, which is realistic and worth keeping.

## 3. Foreign currency → USD

Every cross-currency row carries both the amount paid and the amount received, so the rate is implied. For USD → X
pairs the spread is negligible (std/median below 0.1% for most currencies; INR, EUR and GBP have small rounding
outliers), so the data uses a **fixed table**. Cross pairs (A → B, neither USD) match the USD-implied rate with a median
relative error of 2e-6. The p99 outliers are sub-dollar amounts with rounding.

| Currency | per USD | USD per unit |
|---|---|---|
| EUR | 0.8534 | 1.172 |
| GBP | 0.7742 | 1.292 |
| CHF | 0.9150 | 1.093 |
| JPY | 105.40 | 0.00949 |
| CNY | 6.6976 | 0.1493 |
| INR | 73.444 | 0.01362 |
| RUB | 77.804 | 0.01285 |
| ILS | 3.3770 | 0.2961 |
| CAD | 1.3193 | 0.758 |
| AUD | 1.4128 | 0.708 |
| MXN | 21.1431 | 0.0473 |
| SAR | 3.7511 | 0.2666 |
| BRL | 5.6465 | 0.1771 |
| BTC | 0.0000842 | ~11,874 |

These look like late-2020 rates, not Sep 2022. **Recommendation:** freeze this table (`out/usd_rates.csv`) into every
scenario and use it for the USD-equivalent display and for CTR aggregation, so the numbers match the dataset exactly.

## 4. What one bank can see

![visibility](figures/02_visibility_by_typology.png)

| Typology | Median pattern size | Best single client sees | Playable? |
|---|---|---|---|
| Fan-in / Fan-out | 7–8 | all of it (the hub) | ✓ |
| Gather-scatter | 14 | all of it (the hub) | ✓ |
| Scatter-gather | 14 | half (the source or the gather end) | ✓ |
| Cycle / Random | 3–4 | 2 | ✗ |
| Stack / Bipartite | 4–10 | 1–2 | ✗ |

Pooling every account at the best-placed bank doesn't change the medians. The non-hub typologies can only appear in
the debrief, or would need a rule change such as merging entities (see Q3).

### Multi-account launderers

![multi-account](figures/04_pattern183_multi_account.png)
![timeline](figures/04_multi_account_timeline.png)

- **Within one pattern**, every participating account belongs to a different entity. The data never routes a
  pattern through two accounts of one launderer.
- **Across patterns**, 134 clients have 2+ accounts touching laundering. 38 have a playable feed (≤ 400 txns).
  Pattern 183 is the clean example: account A is nearly dormant until a 6-transaction fan-in on days 5–8, and
  account B carries routine recurring business, then takes a laundering transfer on day 14 (in the hidden tail).
- **The same bank, different entities:** 177 (pattern, bank) cells contain two or more distinct entities from one pattern,
  mostly stack, gather-scatter and bipartite. In the game, a non-client participant at the same bank shows up as an
  external same-bank account (e.g. pattern 79, `figures/04_pattern79_gather_scatter.png`).

## 5. Candidate (bank, launderer) pairs

Funnel (notebook 03, full list in `out/candidates.csv`):

| Step | Pairs |
|---|---|
| All (pattern, client) pairs | 3,596 |
| Cash-out day k in 3–10 | 2,552 |
| ≥ 3 visible laundering txns by day k − 1 | **80** ← the binding constraint |
| Playable feed (15–400 txns in days 1–10) | 71 |
| ≥ 20 playable innocent clients at the same bank | 70 |
| A 6-client set exists that beats every baseline (days 1–10 totals) | 35 (14 scatter-gather, 10 fan-out, 7 fan-in, 4 gather-scatter) |

**Definitions:**
- **Cash-out day k:** the day of the launderer's last visible laundering transaction in the pattern.
  A winning SAR must be filed by **k − 1**.
- **Suspicion day:** the day the 3rd visible laundering transaction lands, as a rough proxy for "a careful player could first reasonably suspect them."
- **Laundering share:** the fraction of the launderer's feed that's laundering.

### Shortlist

| # | Pattern | Typology | Bank (raw name) | Visible share of pattern | Pattern days | Suspicion day | k | Visible laundering txns by k−1 | Feed txns | Laundering share | Notes |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 19 | Fan-in | Golden Bancorp | 100% | 1–4 | 1 | 4 | 7 | 127 | 8% | Short game. Launderer also has 7 CTR days (cash-heavy cover). |
| 2 | 183 | Fan-in | Germany Bank #18 | 100% | 5–8 | 6 | 8 | 4 | 47 | 13% | **Multi-account client** with a dormant account that wakes up. Thinnest signal. EUR-denominated. |
| 3 | 92 | Fan-out | Savings Bank of New Orleans | 100% | 3–7 | 3 | 7 | 10 | 22 | 50% | Thin cover activity, so likely easy. |
| 4 | 211 | Fan-out | Japan Bank #8 | 100% | 6–9 | 7 | 9 | 11 | 116 | 14% | Late start and busy feed, so a good "patience" case. |
| 5 | 93 | Gather-scatter | Sappo Bank | 100% | 3–9 | 3 | 9 | 23 | 57 | 42% | Strong signal, but the baseline check fails (see below). |
| 6 | 127 | Scatter-gather | First Bank of Springfield | 50% | 4–8 | 6 | 8 | 11 | 97 | 12% | Gather end. Includes an innocent fan-in look-alike decoy. |
| 7 | 143 | Scatter-gather | China Bank #2 | 50% | 4–8 | 5 | 8 | 11 | 27 | 48% | High-value launderer ($111M), but a decoy still out-volumes it. |
| 8 | 79 | Gather-scatter | National Bank of the East | 100% | 2–10 | 3 | 10 | 22 | 33 | 73% | Another entity at the same bank is in the pattern. k = N, so SAR by day 9. |

![pattern 127](figures/04_pattern127_scatter_gather.png)
![pattern 211](figures/04_pattern211_fan_out.png)

### Decoy candidates per pair

Each decoy is an innocent client at the same bank: zero labeled transactions on any of its accounts at any bank,
and 15–400 transactions in days 1–10. For each misconception, the table names the strongest decoy that beats the
launderer on that metric. Values are shown as decoy vs. launderer. "Spare" means the decoy isn't in the proposed
6-client set. Full table: `out/shortlist_decoys.csv`.

**Metrics:**
- **CTR-triggering:** days with a CTR flag.
- **Near-$10k cash:** cash transactions worth $8,000–$9,999.
- **Many counterparties:** unique counterparties.
- **One-off payees:** transactions whose (counterparty, amount) pair never repeats.
- **Fan-in / fan-out look-alike:** most distinct senders or recipients in a single day.

| Pair | High volume | CTR-triggering | Near-$10k cash | Many counterparties + one-off payees | Foreign currency | Crypto | Shape look-alike |
|---|---|---|---|---|---|---|---|
| 19 | `7220` $3,525M vs $17M | `5BA0` 10 vs 7 days | `6C80` 10 vs 0 | `CC10` 80 vs 18 cps; 83 vs 15 one-off | `AF40` 70 vs 0 | `6520` (spare) 20 | `CC10` 80 senders/day vs 5 |
| 183 | `4130` $2,522M vs $0.7M | `C420` 10 vs 0 | `CD40` 10 vs 0 | `DAD0` 54 vs 10; 53 vs 6 | `E840` 254 vs 47 | none | `DAD0` 54 senders/day vs 3 |
| 92 | `FF80` $1,272M vs $0.2M | `F080` 10 vs 0 | `FE00` (spare) 7 vs 0 | `4740` 30 vs 13; `4300` 36 vs 12 one-off | `F020` 70 vs 16 | `8BA0` (spare) 20 | `0D20` (spare) 14 recipients/day vs 5 |
| 211 | `DAA0` $596M vs $0.5M | `1C40` 10 vs 0 | `D9E0` 7 vs 0 | `03A0` 52 vs 19; 48 vs 16 | `03A0` 207 vs 110 | none | `03A0` 12 recipients/day vs 8 |
| 93 | `D520` $259M vs $0.5M | `D8E0` 10 vs 0 | `CB00` 7 vs 0 | `1DA0` 66 vs 26; 69 vs 24 | `F130` 70 vs 16 | none | `1DA0` 65 senders/day vs 6 |
| 127 | `0E80` $1,543M vs $0.8M | `EC60` 10 vs 0 | `1D80` (spare) 10 vs 0 | `5120` 26 vs 19; `4ED0` 23 vs 17 one-off | `3100` 60 vs 0 | none | `4ED0`: 23 senders in one day vs 7 |
| 143 | `0FF0` $312M vs $111M | `0DB0` 10 vs 0 | `1170` 7 vs 0 | `2FD0` 41 vs 13; 41 vs 13 | `0ED0` 178 vs 22 | none | `2FD0` 40 senders/day vs 0 |
| 79 | `2DE0` $1,090M vs $1.2M | `C730` 10 vs 0 | `0FE0` 10 vs 0 | `20C0` 80 vs 25; 83 vs 26 | `2E20` 272 vs 14 | none | `20C0` 80 senders/day vs 5 |

The misconceptions each decoy targets:

- **High volume** → "High volume means suspicious."
- **CTR-triggering** → "Triggering a CTR means suspicious."
- **Near-$10k cash** → "Cash just under $10k means structuring." All of these are recurring daily amounts, not
  bursts, so they're good teaching cases.
- **Many counterparties / one-off payees** → "Lots of counterparties (or new payees) means laundering." This is the
  hardest decoy, because it imitates the real tell.
- **Foreign currency** → "Foreign currency means suspicious."
- **Crypto** → "Crypto means suspicious."
- **Shape look-alike** → "Many senders or recipients in a day means fan-in or fan-out." These are innocent bursts
  that look like the typology, without the onward hops.

![contrast](figures/04_ego_8000620C0.png)

### Heuristic baselines (§6)

The check uses the proposed 6-client sets (`out/shortlist_baselines.csv`).
- **Days 1–10 totals:** no baseline picks the launderer in any of the 8 sets. That includes the extra
  "most one-off counterparties" baseline.
- **Day-by-day check:** this simulates a first SAR at the end of each day d < k, using only days 1..d. Two sets fail:
  - **19:** "most CTR flags" on days 1–2. The launderer and the CTR decoy are tied, so this needs a decoy with
    more early CTR days, or a defined tie-break.
  - **93:** "most counterparties" on days 3–6 and "most one-off" on days 4–6. The decoy's activity comes later
    than the launderer's burst, so a different decoy is needed.
- **The other 6 pass on every day.**

![dashboard](figures/04_dashboard_mock_p127.png)

## 6. Open questions and recommendations for review

1. **N = 10 and k ≤ 10.** Accept these, or allow a longer N and accept that the tail days give the launderer away?
2. **Scaling amounts.** Raw amounts reach billions per client. Keep them as-is (the PRD says "keep everything"), or
   apply one display-only scale factor per scenario? Either way, the CTR rule must use the unscaled USD amounts, or
   CTR decoys stop working.
3. **Non-hub typologies.** Cycle, stack, bipartite and random aren't playable from one bank. Options:
   - accept that only 4 typologies appear in play, and teach the others in the debrief and info tab
   - merge same-bank participants of one pattern into a single "launderer client" (177 cells exist), which goes
     beyond what the data does
4. **The one-off counterparty signal is strong** (`figures/02_oneoff_counterparties.png`). Recommendation: add "most one-off counterparties" and
   "most new counterparties so far" to the §6 baselines, and require at least one decoy that imitates it in every
   scenario. Without that, both a simple script and an attentive player can solve every case on the first SAR.
5. **"Foreign" currency is relative to what?** Banks are named for countries, and many accounts transact in their
   home currency (Germany Bank #18 clients use EUR). Options: measure "foreign" relative to USD (simplest), or
   relative to the client's dominant currency (more realistic). Decoy selection used non-USD.
6. **Crypto decoys are scarce.** Bitcoin-format clients sit almost entirely at "Crytpo Bank" entities. Only 2 shortlisted
   banks have one, so a crypto decoy can't be guaranteed in every scenario.
7. **Cash-out day definition.** k uses the last *visible* laundering transaction of the launderer, so the debrief can
   point to it. In 16 of 70 pairs, the pattern continues at other banks after k. That's fine for the debrief graph,
   but worth confirming.
8. **Suggested picks for the 3 v1 scenarios**, to cover distinct typologies, timing and difficulty:
   - **127**: scatter-gather, mid-game, with a strong look-alike decoy
   - **211**: fan-out, late start
   - **183**: fan-in, multi-account, the hardest of the three
   - Reserves: 143 and 79. Fix 19 and 93 first if wanted.
