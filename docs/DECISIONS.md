# Decisions and defaults

These are defaults assumed where the PRD was silent or ambiguous, plus rulings made in review. When an entry is more specific than the PRD, this file wins. Mark each entry **Default** (assumed and not yet reviewed) or **Ruled** (confirmed in review).

## Visibility and display

- **Ruled.** The feed shows only transactions where at least one side is one of the 6 clients' accounts. Other accounts at the same bank are shown as external, with a pseudonymous label. Visibility is implemented as a general "viewer can see this transaction" rule, not hardcoded to one bank, so it carries over to Phase 2.
- **Ruled.** The `Is Laundering` column is never shown. It's ground truth, and the browser only sees it in the debrief.
- **Ruled.** The dashboard has no gaps. Every game day gets a point, and days with no activity show as zero.

## Clients

- **Default.** A client is an entity from `HI-Small_accounts.csv` and can hold several accounts at the bank.
- **Ruled.** A launderer client may hold several accounts (e.g. pattern 183). The spike found that no pattern routes through two accounts of the same entity, so separate entities are never merged into one client in v1.
- **Default.** The 5 innocent clients have no laundering-labeled transactions anywhere in the dataset.

## Profiles and decoys

- **Ruled.** No client's profile, read on its own before the game starts, may look more suspicious than any other. Each profile is chosen to fit that client's activity, decoys included (e.g. the foreign-currency decoy is an importer). Deliberate mismatches between profile and activity, used as clues, are a possible extension, not v1.
- **Ruled.** No artificial decoy built to imitate the one-off-counterparty signal. Instead, every scenario includes a naturally busy innocent client with many one-off counterparties. The lesson is that new counterparties alone aren't enough: look for pass-through (money in, then quickly out, in similar amounts).

## Time

- **Default.** One game day is one calendar day of dataset timestamps, and weekends count.
- **Ruled.** N = 10, using dataset days Sep 1–10. Days 11–18 are a sparse tail where most transactions are laundering. Each scenario's cash-out day satisfies k ≤ 10.
- **Ruled.** No real calendar dates in the UI. Show "Day 1"–"Day 10" plus the time of day. The year and month of the dataset don't matter to play.

## Amounts and currency

- **Default.** The CTR rule is the US one ($10,000 USD-equivalent) for every scenario, whatever the bank's home currency. Threshold cash reporting isn't an international standard. The info tab should say the game uses the US rule.
- **Ruled.** Show raw amounts, unscaled, even when single clients move billions.
- **Ruled.** "Foreign currency" means a currency different from the client's usual one. In practice this matches the bank's home currency, since within a bank almost all clients share one currency.

## Typologies

- **Ruled.** The v1 scenarios use fan-in, fan-out and gather-scatter. Scatter-gather is excluded because from one bank it looks like a plain fan-in or fan-out. Cycle, stack, bipartite and random appear only in the info tab and in debrief explanations.
- **Ruled.** Prefer a gather-scatter scenario over the scatter-gather pick (pattern 127) if a good one passes the checks.

## Out of scope (possible extensions)

- A SAR propagating to other banks that deal with the client, so suspicion can be acted on without the full picture. This would make the non-hub typologies playable.

## CTR

- **Ruled.** Counted per client per day, summed across all of the client's accounts, using only the Cash payment format, converted to USD. Cash-in and cash-out are totaled separately, and either going over $10,000 triggers the flag (this matches FinCEN aggregation). The flagged transaction is the one that pushes a total past $10,000.

## Currency

- **Default.** USD conversion uses a fixed rate table built from the dataset's own cross-currency transactions (the typical paid-to-received ratio for each currency pair), checked against 2022 rates. The table is frozen into each scenario file.

## SAR and cash-out timing

- **Ruled (overrides PRD §3.8 rule 5).** Cash-out happens on day *k*. A SAR is filed at the end of a day, and its result arrives the next morning. A SAR on the launderer **wins only if it's filed on day ≤ *k* − 1**. A SAR filed on day *k* or later is "too late." The latest winning SAR is the evening before cash-out. This matches §4.2's requirement for enough signal by day *k* − 1.

## Tooling

- **Default.** spike/ uses uv with Jupyter notebooks. Key figures are also exported as PNGs to `spike/figures/`.
- **Default.** The Rust workspace is virtual (`members = []`, resolver 3) until step 3 is agreed.
