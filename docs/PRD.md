# PRD: Find the Money Launderer

## 1. Motivation

This game offers hands-on challenges that build your ability to detect money laundering. The player reads real-looking transaction data and has to work out who is laundering money with the same limited view a real investigator gets. Each case should teach something concrete: what a real red flag looks like, and which "suspicious-looking" patterns aren't red flags. Winning should come from deduction, not from luck.

Longer term, the game should also improve detection itself. Anonymized multiplayer games show which laundering strategies get past human investigators and which red flags players catch, which can surface patterns nobody has thought of yet and help train detection against them. The aim is to keep up with the latest laundering techniques and counter-techniques. Phase 1 collects nothing (§9), but shouldn't make this hard later.

Two modes:

- **Single player (Phase 1):** You're a banker with 6 clients. One is laundering money. Catch them before they cash out.
- **Multiplayer (Phase 2):** An Among Us-style social deduction game. Friends watch each other's transactions while also running their own finances, and one of them is the launderer.

**Multiplayer is the main product.** Single player is the practice mode: you're just a banker, and it's where you learn to read the data and get good before playing against friends. That's why it stays deliberately minimal. It's still built first, because multiplayer builds on it.

## 2. Glossary

| Term | Meaning in this game |
|---|---|
| **AML** | Anti-money laundering. |
| **SAR** | Suspicious Activity Report. In this game, filing a SAR means "I think this client is the launderer." It's the player's only accusation action. |
| **Launderer** | The one client whose activity includes laundering. |
| **Decoy** | An innocent client designed to trigger a common *misconception* about red flags (see §4.2). |
| **Cash-out** | The day the launderer's scheme completes and the money is gone. The game ends that morning if the launderer hasn't been caught. |
| **AMLworld / HI-Small** | A public synthetic transaction dataset from IBM ("Realistic Synthetic Financial Transactions for Anti-Money Laundering Models", Altman et al., 2023). It's on Kaggle as *IBM Transactions for Anti Money Laundering (AML)*. HI-Small is the small, high-illicit-ratio variant. Every transaction has a ground-truth `Is Laundering` label. |

## 3. Phase 1: Single-player mode

### 3.1 Premise

You're a banker at one bank, with 6 clients. Exactly one of them is laundering money. Each simulated day you see every transaction that touches your bank. You can't see what your clients do at other banks. That's intentional, because real banks can't either. From the end of day 2, you can file a SAR on one client at the end of each day. You get **two SARs** in total. Catch the launderer **before they cash out**.

### 3.2 Day structure

The game moves **one day at a time**. There's no real-time clock, because no decision happens mid-day. Every decision happens at end of day, after the day's full view.

- Press "Start day *d*." The day's transactions are added to the feed, sorted by timestamp. There's no animation. Each transaction keeps its full timestamp, because order and timing within a day matter (e.g. several deposits just under the threshold a few hours apart).
- After reviewing the day, the player either files a SAR or ends the day.

### 3.3 What the player sees

1. **Transaction feed** for all 6 clients. For each transaction, show **every column the dataset provides**: timestamp, sending and receiving bank and account, amount paid and payment currency, amount received and receiving currency, payment format. Show a USD-equivalent amount alongside foreign-currency amounts.
   - **Counterparty display:** if the counterparty is another of your clients, show their name. Otherwise show a generated counterparty name plus the bank, e.g. `Kestrel Freight Ltd @ Harbor Federal`, as a real bank would see it. The same external account must get the same name every time, so the player can notice repeat counterparties. Names carry no signal (§4.4).
   - **Grouped by counterparty.** Within each client's day, repeat payments with the same counterparty collapse into one row with a count and total, and each new counterparty gets its own row. Past about 10 rows (tunable), the rest collapse into an expandable "+N more" row. Nothing is dropped, and the raw feed with every column is always one tap away.
   - **Payment reference** on every transaction, as a real bank would see it: a short, unverified reference typed by the payer (e.g. `INV 2210`, `LESSONS x10`), a merchant name for card payments, nothing for cash. No quantities, prices or invoice values. Every transaction gets one, the launderer's included, and references carry no signal on their own (see DECISIONS.md).
   - Crypto or Bitcoin transactions (if the dataset has them) appear like any other transaction, with currency and format shown. There's no special mechanic for how exchanges work. The player should know crypto exists, without the details.
2. **Counterparty graph, per client.** The client's accounts sit in the middle, senders on the left, recipients on the right, and counterparties that do both underneath. Each edge is labeled with amount, currency, payment format, and day and time (or count, total and day range for repeat payments). A **day window** shows how the graph looks through any day so far. It's built only from transactions already shown.
3. **Client detail view:**
   - current balance of each account the client holds at your bank
   - full transaction history since day 1, sortable and filterable by direction, format, currency, and counterparty
   - **minimal profile, for readability only:** individual or business, business category if a business (e.g. "restaurant"), account open date, number of accounts. **The profile must carry no signal.** It should be impossible to infer the launderer from it. The same rule applies to names.
4. **Activity dashboard.** One chart per client of daily totals in USD-equivalent: **money in** and **money out** (all formats), plus a line for **net flow since day 1**. It's labeled net flow, not balance, because the data has no opening balances.
5. **Info tab** (always available):
   - the glossary (§2, player-facing wording)
   - **"Red flags vs. traps"**: short bullets on things that really point to laundering, and things that look suspicious but often aren't (e.g. "high volume alone isn't a red flag; some businesses just move a lot of money"). The aim is to teach *why* a pattern is a red flag, not just its shape: a change against the client's own baseline, sustained over several days, with new counterparties that pay once and never return, and money that moves on. It must be written so that it doesn't give away any specific scenario.
6. **Tools, not answers.** The player gets tools that organize visible data (graph, grouping, a first-appearance marker for counterparties, money-in and money-out charts, filters, the day window). The player never gets tools that rank or score clients (alerts, risk scores).

### 3.4 Filing a SAR

- At most 1 SAR per day, filed at end of day. **No SAR on day 1**: the first SAR can be filed at the end of day 2, because one day of activity gives nothing to compare against. A cleared client can't receive a SAR.
- **"Why do you suspect them?"** is an optional free-text box. The answer is saved with the SAR and **not used until the debrief** (§3.6). Nothing during the game responds to it.
- The result arrives **the next morning**, and it's binary:
  - **Launderer** → WIN. Go to debrief. (A SAR can't be late: the game ends at cash-out, §3.5.)
  - **Innocent** → client is marked cleared; SARs remaining −1. If none remain → LOSS. Go to debrief.
  - **Innocent, filed on the last day (*k* − 1)** → LOSS even with a SAR left: the money is gone the next morning. No extra day, no extra attempt. Acting earlier is the whole incentive.
- Wrong SARs give no extra information during the game: the player learns only that it was wrong, not why. The explanation comes in the debrief.

### 3.5 Cash-out (timing pressure)

- Every scenario has a hidden **cash-out day *k***, tied to the data: by default, the day of the launderer's final laundering transaction in the pattern. It's revealed in the debrief, with the transaction that marks it.
- *k* is the only timing number; there's no separate game length. The player plays days 1 to *k* − 1. If the launderer hasn't been caught, the game ends on the morning of day *k*: "the money's gone." Day *k*'s transactions (including the final laundering transaction) are shown only in the debrief. The latest winning SAR is the evening of day *k* − 1.
- The player is told that cash-out exists, **as a general rule only**: "the launderer will cash out at some point, so catch them as early as you can." Nothing more: no day, no hint, and no countdown. **The UI never shows the total number of days** ("Day 5", never "Day 5 of 7"), because that would reveal *k*.
- Scenario requirement: there must be enough signal to make a well-reasoned SAR **by day *k* − 1** (see §4.2).

### 3.6 Debrief (end of game, win or lose)

This is where most of the learning happens.

- Reveal the launderer and the cash-out day.
- Highlight the laundering transactions in their history, using the dataset's ground truth.
- Name the typology (e.g. *fan-in*, *fan-out*, *cycle*, *scatter-gather*, *gather-scatter*, *bipartite*, *stack*), with a short plain-English explanation and a small graph of the money flow, **including the hops that were hidden from you at other banks**.
- **Decoy explanations, framed as misconceptions:** "This looked suspicious because ___, but it isn't really a red flag here because ___."
- **Your SAR timeline:** each SAR with its day and result.
- **Tailored feedback on your reasoning**, if you gave any. Example: "You flagged Client C for its burst of new senders on day 5. That was a one-day event with no money moving on; the real signal was ___."

**How the debrief is produced:**
- Everything listed above except the tailored feedback is **deterministic**, built straight from the scenario file.
- The tailored feedback comes from **one batched LLM call (Claude API) at game end**. That call is the only LLM use in the product; there's none during gameplay. Its context is:
  - the scenario's ground truth: the launderer, the laundering transactions, the typology, the cash-out day, and each decoy's misconception and explanation
  - the player's SAR history: each client, day, result, and free-text reason
- Feedback must be grounded in the scenario's ground truth. It shouldn't invent facts or mention transactions that don't exist.
- If no reasons were given, the LLM call is skipped.
- If the call fails, the deterministic debrief is still shown.

### 3.7 Onboarding: 60-second explainer

A skippable 3–5 card intro covering:
- who you are (banker)
- the goal (find 1 of 6 before they cash out)
- what a SAR is (you get 2, from day 2 onward)
- how to read a client's graph and the day window
- that you can only see your own bank

End on a sample transaction with a callout of each field, and point to the info tab. Target reading time is 60 seconds or less.

### 3.8 Rules summary (canonical)

1. 6 clients, exactly 1 launderer.
2. The game advances one day at a time, by the player, until it ends (rule 7).
3. You see only transactions where at least one side is an account at your bank.
4. 2 SARs per game, at most 1 per day, filed at end of day from day 2 onward, result the next morning.
5. The launderer cashes out on day *k*, which is hidden. The last day you can file a SAR is *k* − 1, the evening before.
6. All transactions are legal and go through. You can't block or deny anything.
7. The game ends on a correct SAR (win), when SARs run out (loss), when the player gives up (loss), or on the morning of day *k* (loss: the money's gone).

## 4. Scenario data: from AMLworld to a playable case

### 4.1 Tech spike (do this first)

Goal: learn what the data supports before locking in the gameplay numbers. Analysis and visualization are throwaway Python (§5).

1. Load HI-Small (`HI-Small_Trans.csv`; the patterns file `HI-Small_Patterns.txt` lists laundering attempts and their typology). **Check the actual columns, currencies, payment formats (including whether there's Bitcoin or crypto), and date range, rather than relying on published figures.** Published figures to check against (see §12):
   - about 5.08M transactions, about 5.2K of them labeled laundering (~0.1%)
   - about 515K accounts across about 20K banks
   - transactions dated roughly Sep 1–18, 2022
   - 8 laundering patterns: fan-in, fan-out, bipartite, stack, random, cycle, scatter-gather, gather-scatter
2. **Keep everything.** Keep all columns and all currencies. Don't filter anything out. Note how to convert foreign-currency amounts to USD (e.g. from paid vs. received amounts, or a fixed rate table).
3. Model the data as a graph: nodes are accounts, edges are transactions.
4. Pick a bank and look at its customers. For each candidate launderer: how many of their transactions are labeled laundering, over how many days, and what typology? How much of the pattern is visible from that one bank? On which day could a careful player first reasonably suspect them, and what's the cash-out day?
5. Build visualizations: one laundering pattern with the bank boundary drawn, plus a few innocent high-activity accounts for contrast.
6. Report: how many days of data there are, how many candidate (bank, launderer) pairs exist, and how many good decoys each has.

### 4.2 Scenario selection criteria

A good scenario has:
- one launderer whose laundering is **at least partly visible** from your bank
- enough signal to SAR the launderer with good reasoning **before cash-out** (by day *k* − 1), with k ≥ 3 so that a winning SAR day exists
- 5 innocent clients from the same bank, including **at least 2 hard decoys**. **Each decoy targets a specific misconception** about red flags, e.g. "high volume means suspicious," "cash-heavy means suspicious," "lots of counterparties means suspicious," "a burst of new senders in one day means fan-in," "foreign currency means suspicious." Record the misconception, because the debrief uses it.
- a launderer who **isn't** the most extreme client on any single simple metric (see §6, heuristic baselines)
- a profile and name for every client that carry no signal

### 4.3 Authoring workflow

Scenarios are **hand-curated with AI help, not generated at runtime.** Candidate scenarios are drafted with AI help from the spike results, then reviewed and edited by hand before being frozen as versioned files. Target: **3 scenarios** for v1, each with 6 clients.

Each scenario file needs:
- the clients (name, profile, accounts)
- every transaction, with all dataset columns plus the ground-truth label
- external counterparty names
- a payment reference for every transaction
- the cash-out day *k*
- the launderer
- the typology and its explanation, plus the hidden hops for the debrief graph
- each decoy's misconception and its explanation

### 4.4 Naming

Swap dataset IDs for readable fake names, generated deterministically. Names must not hint at anything. Business names should match their profile category.

## 5. Technical requirements

- **Language:** Rust for everything authoritative: game logic, hidden information, scenario extraction (dataset → scenario files) and the API. **TypeScript only for the browser app, which displays and never decides.** **Python is fine for throwaway analysis and visualization notebooks**, i.e. anything that isn't part of the core product.
- **Web:** an axum JSON API and a mobile-first TypeScript (React) browser app that holds the days already released and draws them locally. The north star is an app-store mobile app (out of scope now), wrapping the same app or reusing the same API. axum supports SSE and WebSockets natively for multiplayer later. Details: `docs/DESIGN.md` §6.
- **LLM:** the Claude API is used only for the end-of-game debrief call (§3.6). The API key stays on the server.
- **Hidden information stays on the server.** The browser never receives the launderer's identity, laundering labels, the cash-out day, or future days' transactions before the debrief.
- **Durable sessions:** a game in progress survives a page refresh and a server restart. No accounts or sign-in, but every request is authorized with an anonymous player token, and a player can only reach their own games.
- Architecture, storage, and data flow are settled in the design review (§10, step 3) before implementation.

## 6. Testing and evals

- **Unit tests** for the game rules: visibility, grouping (no transaction dropped), money-in, money-out and net-flow totals, the SAR rules (including no SAR on day 1), and cash-out timing.
- **Scenario lint:** for every scenario file, check that there's exactly 1 launderer, 6 clients, only transactions the bank can see, at least 1 laundering transaction visible before day *k*, and every decoy has its misconception and explanation.
- **Heuristic baselines:** run simple strategies against each scenario: "SAR the highest-volume client," "most cash," "most unique counterparties," "most foreign currency." **If any of them wins on the first SAR, the scenario is too easy** and should be redone. Check day by day: a baseline files at the end of each day *d* from day 2 to *k* − 1, using only days 1..*d*.
- **AI agent eval:** a headless harness gives Claude Sonnet the same information and actions as the UI (view the feed, view a client, view the dashboard, advance the day, file a SAR with reasons). Log the result, the day of each SAR, and the stated reasoning. Run about 20–30 games per scenario.

## 7. Success metrics

| Metric | Random-guess baseline | Target |
|---|---|---|
| **First-SAR accuracy** (correct, before cash-out) | 1/6 ≈ 17% | **60–70%** |
| Overall solve rate (within 2 SARs, before cash-out) | 1/3 ≈ 33% | ~75–85% (follows from the first-SAR target) |
| Heuristic baselines win on the first SAR | — | never |
| Solo session length | — | 5–10 min |

The bar is first-SAR accuracy. The second SAR is a safety net, not the main path. Because the target is set that high, the heuristic-baseline check is what keeps "solvable" from turning into "obvious." At 20–30 runs per scenario, a 60–70% first-SAR rate is far above what guessing (about 1 in 6) could produce. Agent results are a proxy, so calibrate them against human playtests.

## 8. Phase 2: Multiplayer (context only, don't build)

4–6 players. By day each runs a cash business; by night they're FBI operatives investigating each other. One player is the launderer. Each player watches 1–2 others and sees only their direct transactions, not the hops in between. Every player has to complete life payments (rent, insurance…). Falling 3 days behind gets you ejected, with interest charged daily until then. Voting: a majority (excluding the suspect) puts someone up for SAR, which gives everyone a full audit of that person. On a later night, a majority can eliminate them. The group has 2 SARs in total, and the last chance to file one is the second-to-last day. The launderer wins by surviving. **A watcher who correctly accuses the launderer earns bonus points**, since only someone watching a player can start a case against them. This suggests a scoreboard across multiple rounds. Whether each player has one watcher or two is undecided (see §11). Multiplayer transactions are **generated by players**, not taken from the dataset. The one Phase 1 requirement this creates: "who can see which transactions" should be a general rule, not hardcoded to "my bank."

## 9. Scope

**In scope (Phase 1):** day-by-day single-player game, 3 curated scenarios, the 60-second explainer, the info tab (glossary plus red flags vs. traps), SAR reasons, the debrief with tailored feedback, a mobile-friendly web UI, durable sessions, and an AI agent eval harness.

**Out of scope:** how crypto exchanges work (crypto transactions are shown, but there's no special mechanic for them); playing *as* the launderer in single player; a native mobile app; CDD/EDD workflows; denying or blocking transactions; user accounts and sign-in, progress tracking, analytics; any LLM use during gameplay (the end-of-game debrief is the only LLM call); cash-threshold reporting (CTR) and structuring, which are an extension with per-country rules; ML model training (GNN, GBDT, etc.); collecting multiplayer data.

## 10. Dev plan (Phase 1)

1. **Tech spike** (§4.1): data findings plus visualizations. *Checkpoint: review.*
2. **Scenario drafting** (§4.2–4.3): 3 scenarios, reviewed, frozen, passing scenario lint and heuristic baselines.
3. **Design:** architecture, data flow, and an end-to-end walkthrough of one scenario with edge cases (refresh mid-game, a SAR on the last day, ending every day without filing). *Checkpoint: design review.*
4. **Implementation:** one scenario playable end to end (intro → days → SAR → debrief), then the other two.
5. **Testing:** unit tests, scenario lint, heuristic baselines, AI agent eval, and manual playtests on a phone.

## 11. Open questions

- Multiplayer: one watcher per player or two? Not urgent. Revisit after single-player playtests.

## 12. Resources

**Dataset and paper**
- Kaggle dataset, "IBM Transactions for Anti Money Laundering (AML)" (the current version; HI-Small is here): https://www.kaggle.com/datasets/ealtman2019/ibm-transactions-for-anti-money-laundering-aml
- IBM AML-Data repo (data description plus a link to the original data): https://github.com/IBM/AML-Data
- Paper: Altman et al., "Realistic Synthetic Financial Transactions for Anti-Money Laundering Models" (NeurIPS 2023 Datasets & Benchmarks): https://arxiv.org/abs/2306.16424
  - NeurIPS proceedings page: https://proceedings.neurips.cc/paper_files/paper/2023/hash/5f38404edff6f3f642d6fa5892479c42-Abstract.html
- IBM AMLSim (an older, separate AML simulator; reference only): https://github.com/IBM/AMLSim

**AML domain (for the glossary, the info tab, and debrief wording)**
- FFIEC BSA/AML Examination Manual (US regulators' reference on CTRs, SARs, and red flags): https://bsaaml.ffiec.gov/manual
- FinCEN guidance on CTR aggregation: https://www.fincen.gov/resources/statutes-regulations/guidance/currency-transaction-report-aggregation-businesses-common
- Federal Reserve BSA/OFAC resources (SAR and CTR FAQs): https://www.federalreserve.gov/supervisionreg/topics/bsa.htm

**Stack**
- axum: https://github.com/tokio-rs/axum
- React: https://react.dev · Vite: https://vite.dev · Capacitor (web app → app stores): https://capacitorjs.com
- Claude API (debrief call and the agent eval harness): https://docs.claude.com
