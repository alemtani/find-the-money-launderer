# Scenario drafts

One file per v1 scenario, for review. **Status: draft.** Nothing here is frozen. The frozen scenario files will be built by the Rust extractor (PRD §4.3) from what's agreed here.

| Scenario | Typology | Bank (dataset name) | k | Status |
|---|---|---|---|---|
| [28](28-gather-scatter.md) | Gather-scatter | UK Bank #29 | 8 | Draft, **reviewed first** (end-to-end scenario) |
| [183](183-fan-in.md) | Fan-in | Germany Bank #18 | 8 | Draft, review later |
| [211](211-fan-out.md) | Fan-out | Japan Bank #8 | 9 | Draft, review later |

**Conventions**
- Client letters match the review graphs (a stable shuffle, so the launderer isn't always A). The launderer is marked here because these are review copies.
- Client IDs are `entity@bank` from `HI-Small_accounts.csv`. The data itself stays in `data/` (gitignored). Regenerate it with `cd spike && uv run python scenario_drafts.py`.
- Profiles follow DECISIONS.md: no legal form shown, ordinary small domestic business as the launderer's cover, no high-risk sectors, imaginary (not real) place names, and each profile fits the client's visible activity.
- Day 1 is Thursday, so days 3, 4 and 10 are weekends. That helps tell weekday businesses from seven-day ones.
- "Alternatives" are other categories that fit the same activity, in case the first choice is rejected.
- Baselines (current rules, SAR days 2 to *k* − 1): highest volume, most cash, most unique counterparties, most foreign currency (not the bank's home currency), most one-off counterparties.
