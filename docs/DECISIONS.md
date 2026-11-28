# Decisions and defaults

These are defaults assumed where the PRD was silent or ambiguous, plus rulings made in review. When an entry is more specific than the PRD, this file wins. Mark each entry **Default** (assumed and not yet reviewed) or **Ruled** (confirmed in review).

## Visibility and display

- **Ruled.** The feed shows only transactions where at least one side is one of the 6 clients' accounts. Other accounts at the same bank are shown as external, with a pseudonymous label. Visibility is implemented as a general "viewer can see this transaction" rule, not hardcoded to one bank, so it carries over to Phase 2.
- **Ruled.** The `Is Laundering` column is never shown. It's ground truth, and the browser only sees it in the debrief.
- **Ruled.** The dashboard has no gaps. Every game day gets a point, and days with no activity show as zero.

## Clients

- **Default.** A client is an entity from `HI-Small_accounts.csv` and can hold several accounts at the bank.
- **Ruled (pending the spike).** When several accounts at the bank take part in one laundering pattern, try to make them a single launderer client. The spike will show whether the data supports this.
- **Default.** The 5 innocent clients have no laundering-labeled transactions anywhere in the dataset.

## Time

- **Default.** One game day is one calendar day of dataset timestamps, and weekends count. Whether N is limited by sparse tail days is for the spike to decide.

## CTR

- **Ruled.** Counted per client per day, summed across all of the client's accounts, using only the Cash payment format, converted to USD. Cash-in and cash-out are totaled separately, and either going over $10,000 triggers the flag (this matches FinCEN aggregation). The flagged transaction is the one that pushes a total past $10,000.

## Currency

- **Default.** USD conversion uses a fixed rate table built from the dataset's own cross-currency transactions (the typical paid-to-received ratio for each currency pair), checked against 2022 rates. The table is frozen into each scenario file.

## SAR and cash-out timing

- **Ruled (overrides PRD §3.8 rule 5).** Cash-out happens on day *k*. A SAR is filed at the end of a day, and its result arrives the next morning. A SAR on the launderer **wins only if it's filed on day ≤ *k* − 1**. A SAR filed on day *k* or later is "too late." The latest winning SAR is the evening before cash-out. This matches §4.2's requirement for enough signal by day *k* − 1.

## Tooling

- **Default.** spike/ uses uv with Jupyter notebooks. Key figures are also exported as PNGs to `spike/figures/`.
- **Default.** The Rust workspace is virtual (`members = []`, resolver 3) until step 3 is agreed.
