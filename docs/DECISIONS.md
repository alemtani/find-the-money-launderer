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

- **Ruled.** Profiles don't show legal form (sole proprietorship, partnership or corporation). All three v1 launderers are sole proprietorships in the dataset, so legal form would be a signal across replays. The profile is: individual or business, category, account open date, number of accounts (PRD §3.3).
- **Ruled.** The launderer's cover is an ordinary small domestic business, chosen to fit its non-laundering activity. The laundering then shows as a change against its own baseline, not something the profile explains away.
- **Ruled.** Names are plausible but imaginary. No real places and no real businesses in names. Invented place names are fine (e.g. Brackenmoor), especially for business types that are normally named after places, like football clubs. Surnames are one option, not the preferred one. This replaces the earlier "prefer surnames to places" ruling, which had no recorded reason; the concern was only ever real places.
- **Default.** No client, decoy or launderer, gets a sector that AML guidance treats as high-risk (car dealers, precious metals, casinos, money transfer, real estate, art, crypto). No name uses shell-company stereotypes ("Holdings," "Capital," "Global," "Trading," "Consulting").
- **Default.** Account open dates are generated deterministically between 2009 and 2021. The launderer is never the newest or oldest account in its set.
- **Ruled (replaces "bank display names stay as the dataset's names").** Every bank gets a generated name fitting its country, and every account a generated number in its country's style, so the game can't be looked up in the public dataset by name or ID. Amounts, currencies and formats stay raw (DESIGN.md §5.3).
- **Ruled.** Timestamps go through one monotone time-of-day warp per scenario: same day, same order, same regularity, different times (DESIGN.md §5.3).
- **Ruled.** Scenario 28 has a British theme: clients are high-street and community institutions (tea room, tied pub, employee-owned department store, driving school, lower-league football club, high-street travel agent). At most two food and drink clients per set. Only names, categories and cover stories change; client IDs and data don't. Both cash-heavy decoys (A and B) stay. Swap one if playtests show the case is too obvious.
- **Ruled.** The football club decoy (28's E) stays, for fun. Football isn't on the high-risk list.
- **Ruled.** Scenario 28's profiles are agreed. Its debrief text, F's cash cover story and E's cheque direction are settled before the scenario is frozen (before building, in step 4), not before design. Design (step 3) starts now: it depends on the scenario file's shape, not its wording.
- **Default.** Themed categories still follow the high-risk exclusion: no bookies, bingo halls or amusement arcades (gambling), no charity shops (charities are their own FATF risk category), no bureau de change, and no launderette (a cash-front cliché, so the profile alone would look suspicious).

- **Ruled.** No client's profile, read on its own before the game starts, may look more suspicious than any other. Each profile is chosen to fit that client's activity, decoys included (e.g. the foreign-currency decoy is an importer). Deliberate mismatches between profile and activity, used as clues, are a possible extension, not v1.
- **Ruled.** Each scenario has at least 2 hard decoys, each targeting a recorded misconception (PRD §4.2). No artificial decoy is built to imitate the one-off-counterparty signal. A naturally busy innocent client with many new counterparties is one decoy type among the others, not required in every scenario (v1 uses it in 211 and 28). Its lesson: new counterparties alone aren't enough. Look for new counterparties that pay once and never return, arriving steadily over several days, with money that moves on. This replaces the earlier ruling that every scenario includes such a client.
- **Ruled.** The decoys that were picked as CTR or near-$10k-cash decoys stay in their sets, recast as "cash-heavy means suspicious" decoys (see Cash below).

## Time

- **Default.** One game day is one calendar day of dataset timestamps, and weekends count.
- **Ruled.** Scenarios use at most dataset days Sep 1–10. Days 11–18 are a sparse tail where most transactions are laundering. Each scenario's cash-out day satisfies k ≤ 10. There's no separate game length N any more: a game plays days 1 to *k* − 1 (see SAR and cash-out timing).
- **Ruled.** No real calendar dates in the UI. Show "Day *d*" plus the time of day, never the total number of days. The year and month of the dataset don't matter to play.

## Amounts and currency

- **Ruled.** Show raw amounts, unscaled, even when single clients move billions.
- **Ruled.** "Foreign currency" means a currency different from the client's usual one. In practice this matches the bank's home currency, since within a bank almost all clients share one currency.

## Typologies

- **Ruled.** The v1 scenarios use fan-in, fan-out and gather-scatter. Scatter-gather is excluded because from one bank it looks like a plain fan-in or fan-out. Cycle, stack, bipartite and random appear only in the info tab and in debrief explanations.
- **Ruled.** Prefer a gather-scatter scenario over the scatter-gather pick (pattern 127) if a good one passes the checks.

## Out of scope (possible extensions)

- A SAR propagating to other banks that deal with the client, so suspicion can be acted on without the full picture. This would make the non-hub typologies playable.
- Per-country cash rules (the US CTR, Canada's and Australia's large-cash reports) and structuring as a typology.
- Each client's expected activity from onboarding (KYC), which would give players a baseline to compare against. In v1 this would conflict with "profiles carry no signal." **Ruled** out of scope for v1, even though real banks have it.
- An optional player feedback form at the end of a game (rating plus free text). **Ruled** out of scope for v1. It comes back as case ratings and feedback in a case library (DESIGN.md §9).
- KYC expected activity in-game is a strong extension, not a footnote: it's the baseline real analysts compare against (DESIGN.md §9).

## Cash (no CTR in v1)

- **Ruled (now reflected in PRD §3.3 and §6).** No CTR mechanic in v1: no CTR flags, no $10,000 line, no "most CTR flags" baseline. Cash-threshold reporting differs by country (the US CTR; no EU-wide bank equivalent; Canada and Australia have their own), and most v1 banks aren't in the US. In AMLworld, laundering pattern hops are 100% ACH, so CTR would only ever appear as a decoy for a rule that doesn't apply at the bank. Cash stays visible as a payment format, and "most cash" stays a baseline. Per-country cash rules and structuring are an extension. This replaces the earlier CTR aggregation ruling and the US-rule default.

## Currency

- **Default.** USD conversion uses a fixed rate table built from the dataset's own cross-currency transactions (the typical paid-to-received ratio for each currency pair), checked against 2022 rates. The table is frozen into each scenario file.

## SAR and cash-out timing

- **Ruled.** No SAR on day 1. The first SAR can be filed at the end of day 2 (one setting, `first_sar_day = 2`). On day 1 every counterparty is new, so there's nothing to compare against, and day 2 is the first day regulars can be told apart from new counterparties. Scenarios need k ≥ 3, so at least one winning SAR day exists. The day-by-day baseline check starts at day 2.
- **Ruled (now reflected in PRD §3.5 and §3.8 rule 5).** Cash-out happens on day *k*. A SAR is filed at the end of a day, and its result arrives the next morning. A SAR on the launderer **wins only if it's filed on day ≤ *k* − 1**. A SAR filed on day *k* or later is "too late." The latest winning SAR is the evening before cash-out. This matches §4.2's requirement for enough signal by day *k* − 1.
- **Ruled (now reflected in PRD §3.4, §3.5 and §3.8; replaces "too late").** *k* is the only timing number. The game plays days 1 to *k* − 1 and, if the launderer is still free, ends on the morning of day *k*: "the money's gone." Days *k* and later are never played; day *k*'s final laundering transaction appears in the debrief. A SAR can't be late, so the outcomes are caught or not caught (ran out of time, ran out of SARs, gave up).
- **Ruled.** A wrong SAR on the last day (*k* − 1) loses, even with a SAR left. No extra day, no same-night retry. Acting earlier is the incentive.
- **Ruled.** The UI never shows the total number of days. "Day 5", never "Day 5 of 7": a visible total would reveal *k*.

## Tooling

- **Default.** spike/ uses uv with Jupyter notebooks. Key figures are also exported as PNGs to `spike/figures/`.
- **Default.** The Rust workspace is virtual (`members = []`, resolver 3) until step 3 is agreed.

## Player tools and display

- **Ruled.** Tools, not answers. The player gets the tools a real analyst has for organizing visible data: the per-client counterparty graph, grouping, a marker for a counterparty's first appearance, money-in and money-out charts, filters and a day window. The player never gets tools that rank or score clients (alerts, risk scores). Judging the clients is the player's job.
- **Ruled.** The per-client counterparty graph and a day window (how the graph looks through day *d*) are part of the player view. Both are built only from transactions already shown.
- **Ruled.** Grouping, not truncation. Each client's day shows one row per counterparty (repeat payments collapsed into one row with count and total), and new counterparties get a row each. Nothing is dropped: overflow collapses into an expandable "+N more" row, and the raw feed with every column is always available.
- **Ruled.** No special treatment for day 1. Every counterparty looks new on day 1, and that's fine, because no SAR is allowed then.
- **Default.** The row limit is 10 per client per day before overflow collapses into "+N more." Tune it in playtests. With grouping, typical client-days have 3–13 rows; only day 1 and one-day bursts exceed 10.
- **Default.** Each client's chart shows daily money in and money out (USD-equivalent, all formats), plus a line for net flow since day 1. Label it "net flow," not "balance": the dataset has no opening balances, and AMLworld doesn't conserve amounts through a pattern (pattern 28's launderer takes in about $160k and then pays out $2.9M), so a balance would go negative.
- **Default.** The pass-through lesson (info tab, debrief) doesn't claim money goes out "in similar amounts." That doesn't hold in AMLworld. Teach timing and one-off counterparties instead.

## Scenario picks

- **Ruled.** v1 scenarios: fan-in 183 (Germany Bank #18), fan-out 211 (Japan Bank #8), gather-scatter 28 (UK Bank #29). Pattern 28 was chosen over 15, which passes the baselines too but has only 2 inflows before it pays out and k = 5. Drafts live in the private admin repository, `drafts/`.
- **Ruled.** 211's client set swaps in `800A60A40` (small daily USD payments) for `800A5D9E0` (near-$10k cash). Under the home-currency definition of "foreign," the spike's set let the launderer lead "most foreign currency" on days 6–8. With the swap, all three scenarios pass every baseline on every SAR day (2 to *k* − 1). The baselines are highest volume, most cash, most unique counterparties, most foreign currency and most one-off counterparties. Ties count as a hit.
- **Ruled.** One scenario first. Scenario 28 is reviewed, frozen, designed and built end to end before 183 and 211 are reviewed in detail. Their drafts are saved for later review.

## Game flow (design step 3)

- **Ruled.** Highlighting marks a counterparty's first appearance and mutes counterparties not active today. No strict day-over-day diff: weekday-only payments would flash as new and gone.
- **Ruled.** The deterministic debrief shows at once (under 1 s; no LLM involved), and a game with no SAR reasons never calls the LLM. The tailored-feedback section has a spinner until the call returns. No fixed latency ceiling, because inference time varies: a 120 s safety timeout only stops a hung call, and a failure offers a retry (at most 3 per game). This replaces the 5 s target and 10 s ceiling.
- **Ruled.** The debrief model is Claude Opus 5.5 (`claude-opus-5-5`), with structured output and the prompt in DESIGN.md §6.7.
- **Ruled.** Each scenario file has an authored day-by-day walkthrough ("when you could have noticed"), shown in every debrief and reviewed with the debrief text before freeze.
- **Ruled.** No restart and no retry in v1: after a wrong SAR or a finished game you already know too much. A dev-only reset (enabled by config, never in production) is the testing kill switch. Retry windows can return with accounts.
- **Default (replaces "a new game once the current one expires" and the 7-day game expiry).** One game per scenario per player, kept until the player is inactive for 180 days. Starting a scenario you already have a game for returns that game.
- **Ruled.** A correct SAR on the last day (k − 1) wins. A SAR takes effect when filed at the end of the day; the cash-out is during day *k*, so the SAR always lands first. In scenario 28 the cash-out is at 01:16 on day 8, and the verdict screen shows the near miss.
- **Default.** Verdict lines (caught, out of SARs, money gone, gave up) are authored per scenario in the flavour of the bank's country (British for 28, German for 183, Japanese for 211), with an English gloss where needed. The rest of the UI stays English.
- **Ruled.** Content (references, counterparty names, case titles, verdict lines, debrief text, walkthrough) gets a plain first version during implementation and improves after playtests. It doesn't affect the architecture; each update is a new scenario version.
- **Ruled.** Give up is an action at any point in play. It ends the game as a loss and goes to the debrief.
- **Ruled.** No cross-game debrief cache. The deterministic debrief is rendered from (scenario version, SAR history); the LLM result is stored on the game so refresh and resume never call it again.
- **Ruled.** Debrief narration is authored and reviewed; the LLM stays grounded in scenario facts. Its style waits on the payment-reference decision.
- **Ruled.** "End-of-game feedback" means the debrief. No analytics.
- **Ruled.** The story briefing names a fictional syndicate and, like profiles and names, carries no signal about any client.
- **Ruled.** A game is pinned to the scenario ID and version it started on.
- **Ruled (now reflected in PRD §3.3 and §4.3).** Every transaction shows a payment reference, and external counterparties show generated names, because a real bank sees both. This replaces the PRD's "no memos" and pseudonymous labels. References are short and unverified (no quantities, prices or invoice values), every transaction gets one in the same style, and the launderer's are plausible for its front. AMLworld has none, so they're authored per scenario and reviewed before freeze. A references-based heuristic baseline guards against leaks (to be defined). Research: DESIGN.md §5.1.

## Architecture (design step 3)

- **Ruled.** The north star is an app-store mobile app (out of scope now). So the server speaks JSON, not HTML, and still releases each day: an app bundle is as inspectable as a browser.
- **Ruled (now reflected in PRD §5 and CLAUDE.md).** Stack: Rust for everything authoritative (game logic, hidden information, extraction, an axum JSON API) with SQLite storage; a TypeScript React + Vite browser app that holds released days and draws them locally, later wrapped with Capacitor. Replaces axum + htmx: an instant slider and swipe need released days in the browser, and htmx's HTML responses can't serve a native app.
- **Ruled.** The browser only displays; Rust decides. Rust computes visibility, first-appearance days, daily totals and the state machine; the browser does slider filtering, grouping and layout.
- **Ruled.** Every action requires `If-Match` (the game version: number of actions applied) and an `Idempotency-Key`. A seen key returns its stored response; a stale version gets `412` with the current view. The player token travels as `Authorization: Bearer`, never in the URL. The API is versioned under `/api/v1/`.
- **Default.** Players pick a case from a list; there's no random draw. A game is started with `POST /api/v1/scenarios/{scenario_id}/games` and then addressed as `/api/v1/games/{game_id}` (DESIGN.md §6.4). The case list never reveals a typology.
- **Default.** Every request except creating a player is authorized with an anonymous player token (random, stored hashed, no personal data). Games are looked up by ID and owner; someone else's game returns `404`. No rate limits in v1 (ruled): they come with real users; a spend limit on the LLM API key caps the cost meanwhile. Accounts, later, claim a player (DESIGN.md §6.3).
- **Ruled.** This repository stays public. Scenario files live in a separate private admin repository (which also holds extractor configs, drafts and drafting tooling) and reach the server through `SCENARIOS_DIR`, filled at deploy; the server records versions in SQLite. The public repository ships a hand-written fixture scenario. The git history and the public dataset can still give answers away; accepted, since a cheater only spoils their own game (DESIGN.md §6.9).
- **Ruled.** HI-Small is CDLA-Sharing-1.0. The game credits IBM's AMLworld dataset and links the licence on an About screen and in the README.
- **Default.** Every response carries the whole visible view, no partial updates. The counterparty graph is plain SVG with its own layered layout, no graph library.
- **Ruled.** The app's TypeScript types for the API (view, actions, debrief) are generated from the Rust types with `ts-rs`, never written by hand, so the two can't drift. CI fails if the generated files are out of date.
- **Ruled.** One job, one place, at the earliest stage that has its inputs. Each fact, check or guarantee has a single owner (scenario lint, the loader, the visibility walk, the answer key), and other code relies on that owner rather than redoing the work. The owner is the earliest stage with what the job needs: extraction, lint, load, then the request. Work that depends only on the scenario never runs per request.

## Implementation plan (step 4)

- **Ruled.** The Rust core is built whole, not slice by slice: the full state machine (all four outcomes, give up, SAR reasons stored), visibility and computed facts, with unit tests. The UI reveals it step by step.
- **Ruled.** Player tokens, ownership checks, SQLite storage with resume by replay, `If-Match` and `Idempotency-Key`, and the dev reset are part of the core flow, not later features: every endpoint depends on them, and adding them afterwards would rewrite every handler.
- **Ruled.** The deterministic debrief and the LLM feedback are separate pieces of work. SAR reasons are captured from the core flow on; only the LLM call comes later.
- **Ruled.** Milestones. Tracks inside a milestone run in parallel.
  - **M0, contract** (serial, short; everything waits on it): the scenario file format as Rust types in `crates/scenario`, the hand-written fixture scenario, the view JSON shape with `ts-rs` types, and the private admin repository with `docs/scenarios/` moved into it.
  - **M1, core flow end to end on the fixture.**
    - A. Data: `crates/extract` with the disguise (DESIGN.md §5.3), payment references and counterparty names (plain first versions), then scenario lint and heuristic baselines. Produces scenario 28's file; also extracts 183 and 211 for an early baseline check only, since re-picking a scenario takes a long time.
    - B. Rust core: `crates/game` (state machine, visibility, facts), then `crates/server` (SQLite, players and ownership, actions with `If-Match` and idempotency, dev `DELETE`, a stub debrief endpoint).
    - C. Web: a bare-bones app against the fixture: a one-case list, briefing, day view as a plain table, End day, File SAR (client and optional reason), the wrong-SAR banner and cleared client, the verdict screen, and a hardcoded debrief (outcome and SARs). Refresh resumes.
    - D. Deploy: pick a host; CI deploys the server and fills `SCENARIOS_DIR` from the admin repository with a read-only deploy key.
    - Exit: the fixture played on a phone through every outcome, then scenario 28 swapped in.
  - **M2, features** (all parallel): visualizations (counterparty graph, money-in/out and net-flow chart, day slider, grouping, first-appearance and muted markers); the deterministic debrief (reveal, highlighted laundering transactions, typology and flow graph, walkthrough, decoys, SAR timeline); LLM feedback (background call, polling, retry, grounding check); the give-up button and the full case list (not started, resume, see debrief); primer, info tab and About screen with placeholder text; the agent eval harness (`crates/eval`, starts step 5's work early).
  - **M3, content and freeze:** rich content for 28 (references, names, debrief text, walkthrough, verdict lines, primer and info-tab text), reviewed, then 28 frozen. Then 183 and 211: review, content, lint and baselines, freeze.
  - **Then step 5:** feedback eval, agent eval runs, phone playtests.
- **Ruled.** The critical path is M0 → track B → wiring track C to it. Tracks A and D run alongside without blocking it.
- **Ruled.** Track B lands as seven pull requests, merged strictly in order, each branched from `main` after the previous one merged. Each is green on its own and leaves no placeholder for a later one to undo.
  - B1, `game` state machine: `Game`, `Sar`, `Rejected` (one reason per illegal case), `apply` and `replay` (DESIGN.md §6.1). Tests: every row of EXPECTED.md's state-machine table; property tests for replay, ended games staying ended, and version = actions applied.
  - B2, `game` visibility and facts: released transactions for day *d* in (day, minute, ID) order, counterparties seen so far (never the hidden hop), USD equivalents, daily money in, out and net flow, first appearance per client. Tests: EXPECTED.md's tables; a property test that day *d*'s release is a prefix of day *d* + 1's.
  - B3, `game` view: `build_view` → `GameView` (status, SAR candidates, SARs left, banner, cleared, verdict line), and a reusable leak scanner run over every state-machine path. Completes `crates/game`.
  - B4, `server` skeleton: config (`SCENARIOS_DIR`, database path, dev mode), `ScenarioStore` with `scenario_versions` and content hashes, SQLite schema and migrations, `POST /players` and the bearer-token extractor, `GET /scenarios`, and the integration harness (real HTTP, temporary SQLite, fixture). Token, UUID and clock are injected so tests are deterministic. Responses are compressed (`tower-http` gzip and brotli), with an integration test that a view comes back compressed when asked.
  - B5, `server` games: start (`201` with `Location`, `409`, `404`), `GET` with `ETag` and `304`, ownership `404`, resume by replay, resume after restart.
  - B6, `server` actions: DESIGN.md §6.4's three steps in one transaction (`428`, stored response for a seen key, `412` with the current view, `422`), every outcome, wrong SAR, give up, double tap.
  - B7, `server` finish: dev `DELETE` (routed only in dev mode), the debrief stub endpoint, and the leak test over HTTP through every outcome, reusing B3's scanner.
  - The `server` coverage floor goes up with each of B4–B7.
- **Ruled.** Every response carries the whole view, with no deltas, and is compressed. Scenario 28's largest view (days 1–7, about 740 transactions) is about 100 KB of JSON and about 15 KB compressed, so a whole game, resume included, moves well under 100 KB. `ETag` with `304` already avoids re-sending an unchanged view.
  - **Alternative, not chosen:** deltas by sequence number (send only transactions after the version the app holds). Pros: smaller responses as days accumulate. Cons: the app has to merge and keep state in sync, which brings in missed-delta and reordering bugs and their tests, to save a few KB per action. Worth it only for far larger scenarios or live multiplayer; `?since_version=n` could be added then without changing the full-view default.
- **Ruled.** SQLite through `rusqlite`, one connection behind a mutex, called with `spawn_blocking`. Writes are tiny and DESIGN.md §6.4's single transaction stays simple.
  - **Alternative, not chosen:** `sqlx`. Pros: natively async, compile-time checked queries. Cons: those checks need a database or offline query data at build time, extra CI work this scale doesn't need.
- **Ruled.** M1's debrief endpoint returns a `DebriefStub` (outcome, last day, verdict line, launderer, SARs): what track C's hardcoded debrief shows. M2 replaces it with `DebriefView`, which needs the flow graph and feedback, so filling it in M1 would mean placeholder values that look real.
- **Open.** The host for deployment (M1 track D).


## Verification (step 4 on)

- **Ruled.** Every change ends as a pull request with its verification in the description (template: `.github/pull_request_template.md`). Claude never merges; the owner reviews and merges.
- **Ruled.** Test-driven development, red-green-refactor, for all authoritative code (`crates/*`). Each new test is first seen failing for the intended reason; the PR description shows that red run (test names and a trimmed failure) and the green run.
- **Ruled.** Refactor is a required step, not an optional one. After green comes a deliberate pass over the change (duplication, long functions, names, test helpers), in its own commit or commits. Tests pass before and after and keep their expected values, except for a deliberate API change called out in the PR. Mutants and coverage run after the refactor, on the final code. The PR's "Refactor" section records what was cleaned up, or why nothing needed it. Mutation testing and coverage measure the tests, not the design, so they don't replace this step.
- **Ruled.** Functions in `crates/*` stay under 80 lines: `clippy::too_many_lines` is on with the limit in `clippy.toml`, so a longer function fails CI. An exception needs `#[allow(clippy::too_many_lines)]` with a comment saying why, reviewed in the PR.
- **Ruled.** No tautological tests. Expected values are worked out by hand from the fixture, never by calling the code under test or a copy of its logic. Tests go through the public API and assert on behavior; never mock the unit under test or assert that a mock was called; no unread snapshots. Invariants (warp keeps day order, maps one-to-one, replay gives the same state) are property tests with `proptest`.
- **Ruled.** Mutation testing blocks merges. CI runs `cargo-mutants --in-diff` on changed Rust code; a missed mutant fails the build. An equivalent mutant (one that can't change behavior) is skipped in code with `#[mutants::skip]` and a comment saying why, reviewed in the PR. Not run on `web/`, which only displays.
- **Ruled.** Coverage is a floor, not a target, measured with `cargo-llvm-cov`. `crates/game` must stay at or above 90% line coverage. Every other crate has a floor in a checked-in file that CI enforces and that only ever goes up.
- **Ruled.** Test layers:
  - Unit: each state transition, visibility rule and computed fact, in the crate.
  - Integration: the real axum app with a temporary SQLite database and the fixture, driven over HTTP: every outcome, wrong SAR, give up, stale `If-Match`, replayed `Idempotency-Key`, resume after restart.
  - Leak test: the fixture played through every outcome, scanning every response before the debrief for the launderer, `Is Laundering`, the cash-out day and future days' transactions. Enforces the hidden-information hard rule.
  - E2E: Playwright against the real server and web app on the fixture, at phone viewport, at least one test per outcome.
- **Ruled.** A frontend change carries visual evidence produced by the passing Playwright run: phone and desktop screenshots, embedded in the PR description from the orphan branch `pr-evidence` (one folder per working branch; fixture data only), and the run's videos in the CI artifact. Pixel-diff visual regression tests are not used while the UI is still changing.
- **Ruled.** Enforcement: CI required checks (fmt, clippy with `-D warnings`, tests, coverage floors, mutants, `ts-rs` freshness, `tsc`, lint, web unit tests, Playwright) and branch protection on `main` (pull request required, no force pushes or deletion, rules apply to admins). The CI workflow is built in M0; its checks become required on `main` as they land.
- **Ruled.** Exempt: `spike/` (throwaway analysis) and docs-only changes. Authored content (references, names, debrief text) is checked by review and scenario lint, not TDD.
- **Alternative, not chosen.** Proving red first through a test-only commit before each fix commit. Pros: visible in history, checkable by checking out the commit. Cons: lost on squash merge, and adds commit ceremony; the red run in the PR description is equally auditable.

## Contract (M0)

- **Ruled.** Scenario file: one JSON file per scenario version (`<id>/v<n>.json`), with a `format_version` the loader checks. Rust types in `crates/scenario`. Everything hidden (launderer, laundering labels, *k*, cash-out transaction, typology, hidden hops, debrief text, walkthrough, decoy explanations, verdict lines) sits in one `answer` part of the type, never as fields on transactions or clients, so code that builds a view can't reach it by accident. The file holds days 1 to *k* only and no calendar dates: a day number and a minute of the day.
- **Ruled.** The loader checks the format version, parses (refusing unknown fields) and puts the transactions in (day, minute, transaction ID) order. Releasing day *d* is then a prefix of that one sorted list, found by binary search, so no request filters or sorts, and day *d*'s release is a prefix of day *d* + 1's by construction. Code that builds a scenario in memory (the extractor, before running heuristic baselines) writes it out and loads it back before releasing anything from it; debug builds check the order and panic if it was skipped. Every other check is scenario lint (`scenario::lint`): structural (duplicate or dangling IDs, days outside 1..*k*, a cash-out that isn't the launderer's last laundering transaction on day *k*, a missing USD rate, a transaction that touches no client's account) and, from M1, content (6 clients, visibility, baselines, no dataset IDs). Lint is a CI control in the admin repository: its workflow runs the `scenario-lint` command (from `crates/scenario`, installed from this repository's `main`) on every scenario file on each pull request and push, so a broken file fails before it is merged and only files that passed reach `SCENARIOS_DIR`. The server doesn't re-check them.
  - **Alternative, not chosen:** lint refusing a file whose transactions aren't in order, instead of the loader sorting them. Pros: the loader stays parse-only. Cons: a correct file fails on something cosmetic, and every extractor has to write in exactly this order.
  - **Alternative, not chosen:** also running the structural checks when the server loads a file. Pros: catches a file that reached `main` without CI (a direct push). Cons: a second gate doing the first one's job, in the wrong place; a bad file should fail review, not a deploy.
- **Ruled.** The loader reads every format version ever shipped, upgrading old ones when it reads them. Games are pinned to a scenario version and content hash, so an old file can't be re-exported in a new format. Format bumps should be rare.
- **Ruled.** Amounts are `f64` (JSON numbers, `number` in TypeScript). Totals are summed in a fixed order (day, minute, transaction ID). Equality goes through one helper with a tight relative tolerance (1e-9), used by tests and by baseline ties. USD equivalents come from an approximate rate table anyway, so exact decimals would be false precision.
  - **Alternative, not chosen:** decimal strings (`rust_decimal`). Pros: exact. Cons: parsing on both sides, strings in charts, and exactness the rate table can't back.
- **Ruled.** The view shows the weekday next to the day ("Day 3 · Saturday"). It isn't a calendar date, and it lets players tell weekday businesses from seven-day ones. The scenario stores day 1's weekday.
- **Ruled.** A transaction with both sides in the same client's accounts (a currency conversion within one account, a transfer between two of a client's accounts) is shown in the feed but counts as neither money in nor money out, and its counterparty is not a new counterparty. Otherwise each conversion counts twice as volume.
- **Ruled.** No per-account balance (replaces PRD §3.3's "current balance"): the data has no opening balances. Net flow since day 1 is shown instead.
- **Ruled.** Grouping happens in the browser, so the "no transaction dropped" test is a web unit test (Vitest), not a Rust one.
- **Ruled.** API and view types are generated from Rust with `ts-rs` into `web/src/api/generated/`: view, action and debrief types in `crates/game` (`game::view`), request, response and error wrappers in `crates/server` (`server::api`). Stored actions use the same JSON as the API, so changes to `Action` must keep reading old games.
- **Ruled.** The server holds scenarios in memory behind a `ScenarioStore` (get by ID and version, shared by every game on that version). It loads every file at startup for now; the same interface can load on demand with a size-limited cache later. A game's released transactions and facts depend only on (scenario version, day), so they can be cached across games if the 1 s target ever needs it.
- **Ruled.** The admin repository's CI installs the tools from the tip of this repository's `main` and runs lint and baselines on the committed scenario files, on each pull request, each push and daily. The server is deployed from `main`, so `main`'s lint is the one a file must pass; the log names the commit used, and the daily run catches files already merged when lint gets stricter here.
  - **Alternative, not chosen:** pinning a commit of this repository in the admin repository and bumping it by hand or by bot. Pros: reproducible runs; a change here can't turn admin CI red on its own. Cons: a bump for every lint change, and a forgotten bump lets admin CI pass files the deployed server's lint would refuse. Extraction runs locally (it needs the dataset) and its output is committed. Deploy checks out the admin repository's `main` with a read-only deploy key into `SCENARIOS_DIR`. Branch protection is required on this repository's `main` only.
- **Ruled.** The fixture (`fixtures/scenarios/fixture/v1.json`) is hand-written, not from the dataset: *k* = 4, about 40 transactions, covering a multi-account client, a payment between two clients, a conversion within one account, a day with no activity, foreign currency, cash, a hidden hop and the cash-out on day *k*. Its expected values are worked out by hand in `fixtures/scenarios/fixture/EXPECTED.md`, and its hidden text carries `[leak:…]` markers for the leak test.
- **Ruled.** The fixture stays in this repository, not the admin one. It's test data for the code that defines a valid scenario (types, loader, lint), not an answer key, and public CI and contributors need it. The test `the_fixture_has_no_problems` runs lint on it in every CI run, the same gate the admin repository's CI applies to real files, so code may assume it's valid. If the fixture is ever deployed as a playable case, the deployed copy goes through the admin repository and its gate like any other scenario.
