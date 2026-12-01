# Design (PRD §10 step 3): single player

**Status:** draft 1, the foundation. It covers the player journey, requirements and edge cases. **Architecture isn't written yet.** It comes next, after we discuss the state-machine approach. Everything here is built around scenario 28 (`docs/scenarios/28-gather-scatter.md`). Phase 2 (multiplayer) is out of scope.

Where this draft differs from the PRD or DECISIONS.md, it says so in §5. Rulings from review are recorded in DECISIONS.md under "Game flow"; P1 (payment references and counterparty names) is ruled in.

## 1. Goals

1. Help people get better at spotting laundering: real red flags vs. things that only look suspicious.
2. Longer term (the multiplayer motive, context only): anonymized play data shows which patterns players catch and miss, which can feed detection work. Phase 1 builds nothing for this, but it shouldn't make it hard later (see §6).

## 2. The player journey, illustrated with scenario 28

Six clients at UK Bank #29 (days are shown as "Day *d*", never "of 7"): **A** The Primrose Tea Rooms, **B** The Wheatsheaf (pub), **C** Ashworths (department store), **D** J. Hartree School of Motoring (the launderer, hidden), **E** Brackenmoor Athletic FC, **F** Wattlebird Travel. N = 10 days, hidden cash-out day k = 8.

| # | Step | What the player sees and does | Scenario 28 example |
|---|---|---|---|
| 1 | **Start** | A random scenario is picked (only one for now). Story briefing, then the skippable 60-second primer (PRD §3.7). | "Word is that one of your six clients is washing money for a syndicate. Find them before the money's gone." You can only see transactions that touch your bank. |
| 2 | **Day 1** | Six client tabs. Per client: counterparty graph, transaction table (grouped by counterparty, expandable), money-in/out chart. **No actions except "End day."** | Primrose pays the same account £12,967 cash and £3,884 card. Hartree takes about £1,100 in lesson fees and a few payments from senders at other banks. Everything is new on day 1, so nothing stands out. |
| 3 | **Day 2** | Same view. Counterparties seen before are muted; first appearances are marked. A day slider shows any earlier day (view only). Two actions: **File SAR** or **End day**. | Primrose, Wheatsheaf and Ashworths repeat yesterday exactly. Hartree has more one-off senders, each from a different bank. Brackenmoor gets one £821,287 cheque. |
| 4 | **Days 3–5** | Same. | Day 4: Hartree starts paying out to new recipients in EUR, USD, CAD and CNY. Day 5: Hartree pays out €2.5M, **and** Brackenmoor receives 42 one-off transfers from 22 banks (£2.4M). That's the trap. |
| 5 | **File a SAR** | Pick a client from a dropdown and optionally say why. Confirm. The day ends and the next day loads. | End of day 5: SAR on Brackenmoor, reason "42 new senders in one day, looks like fan-in." |
| 6 | **Wrong SAR** | Next morning: a red banner says the client isn't the launderer. 1 SAR left. Their tab stays visible but faded and marked *Cleared*, and they leave the SAR dropdown. | Day 6: "Brackenmoor Athletic FC is clean. 1 SAR left." |
| 7 | **Game ends** | No next day. A verdict screen with a short, British-flavoured line, then the debrief. | End of day 6: SAR on Hartree, reason "strangers paying in once, then money going abroad." Verdict: **"Nicked."** (No correct SAR by the end of day 7: day 8 never comes. **"Done a runner. The money left at 01:16 on day 8."**) |
| 8 | **Debrief** | The deterministic part shows at once; tailored feedback fills in when the LLM call returns, with a spinner on that section only (§5 P4). | Reveal Hartree and day 8. Flow graph: 12 senders → Hartree → 13 recipients. Day-by-day "when you could have noticed." Your SARs: Brackenmoor (day 5, wrong) with feedback on your fan-in reasoning: one day, and the money stayed put. Hartree (day 6, right). Decoy explanations for A, B, C, E, F. |
| 9 | **After** | The debrief stays viewable. No retry of a case you've already finished: you know the answer. A new game is possible once this one expires (§5 P6). | |

### How a game can end

| Trigger | Result | Verdict line (placeholder) |
|---|---|---|
| SAR on the launderer (any day 2 to k − 1, here 2–7) | Caught | "Nicked." |
| Second SAR on an innocent client | Not caught: out of SARs | "Wrong 'un, twice." |
| End of day k − 1 (here day 7) with no correct SAR, including a wrong first SAR filed that day | Not caught: the money's gone | "Done a runner." |
| Player gives up | Not caught: gave up | "Fair play for trying." |

A correct **first** SAR also ends the game. The game never goes past day k − 1, and *k* is the only timing number (no separate game length). There's no "too late": a SAR can only be filed while a win is still possible.

## 3. Requirements

### Functional
1. The journey in §2, with the end states in the table above.
2. **Primer and briefing:** a skippable intro at the start, and both reachable at any time (info tab).
3. **Resume:** leaving and coming back returns you to the same day and state.
4. **Give up** (go straight to the debrief), with a confirm. There's no restart and no retry (§5 P6). A dev-only reset exists for testing.
5. **Day slider:** look at any earlier day's view. It's view only; you can't act on a past day.
6. **Debrief** as in PRD §3.6, plus a day-by-day walkthrough (§5 P5) and per-SAR tailored feedback when reasons were given.
7. Scenario picked at random from the available set.

### Non-functional
1. **Fast:** any day loads in under 1 s. (The data is tiny: scenario 28 has about 740 transactions in total.)
2. **Durable:** a game survives refresh, closing the tab and a server restart (PRD §5).
3. **Isolated:** each player's game is separate, keyed by an unguessable ID. No game can see or change another.
4. **Hidden information never reaches the browser** before the debrief: the launderer, labels, k, future days. This includes tampered URLs (asking for day 9 on day 4 returns nothing new).
5. **Mobile first:** playable on a phone (tabs, graph, table).
6. **Bounded LLM use:** one call per game at most, only when reasons were given, never repeated on refresh, with reason length capped. Target about 5 seconds, hard ceiling 10 seconds, then fall back to the deterministic debrief.
7. **No signal outside the data:** the briefing, profiles, counterparty names and payment references (P1) must not point at any client.

### Out of scope
Auth, accounts, history across games, recommendations, choosing or rating scenarios from a library, difficulty tiers, restart and retry, multiplayer.

## 4. Edge cases

| Case | Behaviour |
|---|---|
| Refresh, quit and come back | Resume the same screen (game token kept on the device, §6.3). |
| Server restarts mid-game | Resume. Games are in durable storage. |
| Browser storage cleared, or a different device | The game is lost; start a new one. Accepted without auth. (Possible: a "resume link" with the game ID.) |
| Same game open in two tabs | Each action carries the game version it was taken on. A stale action is rejected ("this game moved on in another tab") instead of filing a second SAR or skipping a day (§6.3). |
| Double click on "End day" or "File SAR" | Same mechanism, plus an idempotency key per tap; only the first counts. |
| SAR on day 1, on a cleared client, or on an unknown client | Not offered in the UI and rejected by the server. |
| Wrong first SAR on the last day (day 7) | Not caught: the money's gone the next morning. No extra day or attempt. |
| Ending every day without filing | After day 7: "the money's gone," debrief. |
| Counting the days to guess the deadline | No total is ever shown, and scenarios have different *k* (28 and 183: 8, 211: 9). |
| Wants to start over (mid-game or after the debrief) | Not offered. Give up instead; a new game is possible once this one expires (§5 P6). Clearing browser storage also starts fresh; that's accepted without auth. |
| Developer testing | A dev-only reset, switched on by config and never in production, discards the current game. |
| LLM call fails or times out | The deterministic debrief shows anyway, with "tailored feedback unavailable" and a retry. |
| Refresh while feedback is generating | No second call; the page picks up the same pending result. |
| Huge or hostile reason text | Capped length; treated as data in the prompt; output must only reference the scenario's facts. |
| Scenario file updated while a game is in progress | A game is pinned to the scenario version it started on. |
| Revisiting a finished game | Shows the same stored debrief. |

## 5. Pivots from the brain dump, and their rulings

| # | Topic | Ruling (review, 2026-12-01) |
|---|---|---|
| P1 | Payment references on transactions | **In.** Every transaction gets a payment reference, and external counterparties get generated names. KYC expected activity is an extension, out of scope. Research and safeguards below. |
| P2 | Highlighting | Mark first appearances, and mute counterparties not active today. No strict day-over-day diff. |
| P3 | When the game ends | A correct first SAR ends it too. *k* is the only timing number: play ends after day k − 1, a wrong SAR that day loses, no total days shown. See §2. |
| P4 | Debrief loading | The deterministic debrief shows at once. A spinner on the tailored-feedback section only. Target about 5 s, hard ceiling 10 s, then fall back. |
| P5 | "How I could have spotted it" | An authored day-by-day walkthrough in each scenario file, in every debrief. Reviewed with the debrief text before freeze. |
| P6 | Restart loophole | No restart, no retry. A new game is possible once the current one expires. A dev-only reset for testing. Expiry with retry periods can come back with long-term user tracking. |
| P7 | Debrief caching | No cross-game cache. The deterministic part is rendered, never generated; the LLM result is stored on the game. |
| P8 | Creative narration | Authored and reviewed; the LLM stays grounded. References are in, so narration can use the front story. |
| P9 | End-of-game feedback | It means the debrief. An optional feedback form is an extension, out of scope. No analytics. |
| P10 | Story briefing | A fictional syndicate. The briefing carries no signal (NFR 7). |
| P11 | Scenario versions | A game is pinned to the scenario version it started on. |

### P1 research: what does a real banker see about a payment?

The principle is to show what a real bank sees. From memory of the main payment systems (worth verifying before we fix limits in code):

| Payment type | What the bank sees beyond amount, date and accounts |
|---|---|
| UK Faster Payments, Bacs | Payee name (checked by Confirmation of Payee) and an **18-character reference** the payer types. Unverified. |
| International wire (SWIFT MT103) | Names and addresses of both parties, plus **remittance info: 4 lines of 35 characters**, free text from the payer (e.g. `INV 2210`). |
| International wire (ISO 20022) | The same, plus up to **140 characters** of remittance text, optional structured invoice references, and an optional **purpose code** (`GDDS` goods, `SUPP` supplier payment, `SALA` salary). |
| Card | Merchant name and a **merchant category code** (e.g. 5812 restaurants). |
| Cheque | Payee name; the memo line, if any, is rarely captured. |
| Cash | Amount and branch. Nothing else. |
| Trade finance (letters of credit) | Invoices, bills of lading, a description of the goods. **But most trade is "open account,"** often cited as about 80%, where the bank sees only the wire and its reference. |
| KYC file (onboarding) | Business type, **expected activity** (turnover, main countries, purpose of the account), and periodic reviews. |

What this means for the game:
- **A bank sees a short, unverified reference, not the substance.** No quantities, unit prices or invoice values. A payer can type anything. That's why trade-based laundering (over-invoicing) is so hard for banks to catch: they don't know what the goods were worth. So references are naturally discreet; they won't say "£8M overpaid."
- **Real banks see counterparty names.** Our pseudonymous `Acct ••4821 @ Harbor Federal` labels are less realistic than names. The same no-signal rule applies.
- **Real banks have expected activity from KYC.** DECISIONS.md lists it as an extension because it conflicts with "profiles carry no signal." On realism grounds it's a stronger case than references: "expected turnover £5k/month, UK only" against Hartree's €2.5M payment is exactly how real alerts get reviewed.

Safeguards for references:
- **Every row gets one,** launderer included, from the same generator style, so "no reference" never marks anything.
- **The launderer's references are plausible on their face** for the front (e.g. lesson block bookings, a "vehicle purchase" for a driving school's new car). The tell stays the pattern plus the mismatch with the business, not the wording.
- **A baseline guards against leaks:** add "most unusual references" to the heuristic baselines. If it wins on the first SAR, the references are a giveaway.
- **AMLworld has no references,** so they're authored per scenario (templates by client category, counterparty role and format), reviewed like the debrief text.
- **Architecture impact:** none beyond an optional reference (and counterparty name) field on each transaction in the scenario file.

## 6. Architecture

### 6.1 Game state machine (agreed in review)

A finite state machine whose states carry data. Two states:

```rust
enum Game {
    Playing { day: u8, sars: Vec<Sar> },                 // day 1 is just Playing { day: 1, .. }
    Ended   { outcome: Outcome, sars: Vec<Sar>, last_day: u8 },
}
enum Action  { EndDay, FileSar { client: ClientId, reason: Option<String> }, GiveUp }
enum Outcome { Caught, OutOfSars, MoneyGone, GaveUp }

fn apply(game: &Game, action: Action, scenario: &Scenario) -> Result<Game, Rejected>
```

- **The launderer and k live in the scenario, not the state.** The state is only what the player did, so it can be stored, logged and replayed without holding hidden information.
- **No "first day" or "intro" state.** "No SAR on day 1" and "no SAR on a cleared client" are checks (`day >= scenario.first_sar_day`, cleared = innocent clients in `sars`). The intro is a screen: before Start there's no game.
- **The "wrong client" banner** needs no state of its own; it's worked out from the last SAR.
- **The debrief's LLM feedback is a separate, concurrent machine** on an ended game: not needed → pending → ready or failed. It can't affect the game.

Transitions, with scenario 28 (k = 8, last day 7):

| From | Action | Checks | To |
|---|---|---|---|
| Playing(d) | EndDay | — | d < 7: Playing(d+1) · d = 7: Ended(MoneyGone) |
| Playing(d) | FileSar(c) | d ≥ 2, c is a client, c not cleared | |
| | | c = Hartree | Ended(Caught) |
| | | c innocent, now 2 SARs | Ended(OutOfSars) |
| | | c innocent, 1 SAR, d < 7 | Playing(d+1) |
| | | c innocent, 1 SAR, d = 7 | Ended(MoneyGone) |
| Playing(d) | GiveUp | — | Ended(GaveUp) |
| Ended | anything | — | rejected (the dev reset is outside the machine) |

### 6.2 Stack and shape (agreed in review)

**North star:** an app-store mobile app (out of scope now). Two consequences: the server speaks **JSON**, not HTML, so a future app reuses it; and the server still releases each day, because an app bundle is as inspectable as a browser (no offline play, and hidden information stays on the server).

**Interactivity:** scrubbing the slider and swiping between days must feel instant. Days 1..*d* are no longer hidden once released, so the browser holds all of them and redraws locally with no network round trip.

| Layer | Choice | Why |
|---|---|---|
| Authoritative core | Rust: `scenario`, `game`, `extract`, `server` (axum JSON API), later `eval` | Hidden information, rules and extraction in one tested place. |
| Storage | SQLite, one file | Durable across restarts, no database server, enough for this scale. |
| Browser app | TypeScript, React + Vite, installable as a web app | Most mature tooling for charts, SVG and gestures. Later wrapped with Capacitor for the app stores. |
| Counterparty graph | Plain SVG, own layered layout | The PRD fixes the layout (senders left, recipients right, both ways underneath); no graph library needed, and it ports to an app. |

**The browser only displays; Rust decides.** Rust computes everything the PRD says is tested (visibility, first-appearance day per counterparty, daily money in, money out and net flow, the state machine). The browser does presentation only: slider filtering, grouping rows, layout. The agent eval harness uses the same API, so it sees exactly what a player sees.

```
Rust (authoritative)                          Browser (displays only)
────────────────────────────────────         ─────────────────────────────
extract  CLI: data/raw → scenario files        React + TS app
scenario types, loading, lint                  · tabs, slider, swipe
game     state machine, visibility, totals     · graph, charts, tables
server   axum JSON API + SQLite   ◄── JSON ──► · holds days 1..d, draws locally
```

### 6.3 API

All under `/api/v1/` (versioned: app-store clients lag behind the server).

| Method and path | Does | Returns |
|---|---|---|
| `POST /api/v1/games` | Start a game: random scenario, pinned version | `201`, the game token and the view |
| `GET /api/v1/game` | Read the current game (resume) | `200` view with `ETag`, or `304 Not Modified` |
| `POST /api/v1/game/actions` | `{ "type": "end_day" }`, `{ "type": "file_sar", "client": "D", "reason": "…" }` or `{ "type": "give_up" }` | `200` new view with `ETag` |
| `GET /api/v1/game/debrief` | The debrief, once the game has ended | `200` deterministic part plus feedback status (`not_needed`, `pending`, `ready`, `failed`) |
| `DELETE /api/v1/game` | Dev reset; exists only when dev mode is on | `204` |

**Headers**

| Header | On | Purpose |
|---|---|---|
| `Authorization: Bearer <token>` | every game request | Identifies the game. The token is random and unguessable, kept on the device (browser storage now, secure storage in an app). It goes in a header, not the URL, so it doesn't end up in logs or history. |
| `ETag: "v<n>"` | every view response | The game's version: the number of actions applied so far. |
| `If-None-Match: "v<n>"` | `GET /game` | Cheap re-checks: `304` if nothing changed. |
| `If-Match: "v<n>"` | every action | "I'm acting on version *n*." Catches a second tab or a stale screen. Missing → `428 Precondition Required`. |
| `Idempotency-Key: <uuid>` | every action | One key per player intent, made by the browser and reused on every retry of that intent. Missing → `428`. |

**How an action is handled** (in one SQLite transaction):
1. The `Idempotency-Key` has already been seen for this game → return the stored response for it. Nothing is applied again.
2. `If-Match` isn't the current version → `412 Precondition Failed`, with the current view, so the browser shows "this game moved on" and redraws.
3. Otherwise run `apply`. Illegal (day 1 SAR, cleared client, ended game) → `422` with a reason, nothing stored. Legal → store the action with its key, return `200` with the new view and the new `ETag`.

**Disconnects and resume**

| What happened | What the player sees |
|---|---|
| The request never reached the server | The browser retries with the same key and version; it's applied once. |
| The server applied it but the response was lost | The retry hits rule 1 and gets the stored response. Never a double SAR or a skipped day. |
| The browser closed before retrying | On reopen, `GET /game` returns the true state: the action either happened or it didn't. |
| Refresh, come back days later, server restarted | `GET /game` with the stored token rebuilds the view from the stored actions. |
| Second tab, or a double tap | Same version for both: the first wins, the second gets `412` (or the stored response, if it's a retry of the same tap). |
| Token lost (storage cleared, other device) | No game; start a new one. Accepted without auth. |

Why a version and not the day: a wrong SAR and "End day" both move the day forward, but give up doesn't, and the version is a plain counter that changes on every action.

### 6.4 The view

What `GET /game` and every action return. It's the whole visible state each time (about 100 KB of JSON for days 1–7, about 15 KB compressed), so there are no partial updates to get out of sync.

- **Status:** `playing` with the current day, or `ended` with the outcome. SARs filed (day, client, result, reason), SARs left, cleared clients, and the latest SAR result for the morning banner.
- **Clients:** name, profile, accounts, one-line description.
- **Transactions, days 1..*d* only:** every dataset column except the label, plus the payment reference, counterparty name and bank, and a USD equivalent.
- **Facts computed by Rust:** first-appearance day per counterparty and client, daily money in, money out and net flow per client.
- **Never included before the game ends:** the launderer, the labels, *k*, days after *d*, and the number of days left or in total (which would reveal *k*).

### 6.5 Storage (SQLite)

- `games`: token, scenario ID and version, created, last action time (the 7-day expiry runs off this).
- `actions`: game, sequence number (the version), idempotency key (unique per game), the action, the stored response, time. The state is `apply` replayed over these.
- `debriefs`: game, feedback status, the LLM output, error, time.

An hourly sweep deletes games with no action in 7 days.

### 6.6 Debrief

- The deterministic part is rendered from (scenario version, SAR history) whenever it's asked for; it's never stored or generated.
- When a game ends with at least one SAR reason, the server starts the LLM call in the background (one per game). The browser polls `GET /game/debrief` about once a second. The target is about 5 s; at 10 s the call is abandoned, the status becomes `failed`, and the browser offers a retry.
- The prompt holds the scenario's ground truth and the SAR history. Reasons are capped in length and marked as player text, not instructions.

### 6.7 Repository layout

```
crates/scenario   scenario types, loading, lint
crates/game       state machine, visibility, totals (pure; most unit tests)
crates/extract    CLI: data/raw → scenario files
crates/server     axum JSON API, SQLite, debrief call
crates/eval       agent eval harness (later)
web/              React + TypeScript app
scenarios/        frozen scenario files, versioned
```

### 6.8 Still open

- **Scenario file format:** JSON per version (e.g. `scenarios/28/v1.json`) with the contents in PRD §4.3. Details are settled with the extraction code.
- **Committing scenario files:** they contain a slice of the dataset. Check that the Kaggle licence allows sharing a subset before committing them.
- **Writing references and counterparty names** for scenario 28, before freeze.
- **The debrief prompt** and model choice, inside the 10 s limit.

### 6.9 Constraints carried from earlier

- **Game state vs. view state:** the open tab, slider position and open dialogs are view state. They live in the browser, not the game.
- Durable per-game storage that survives restarts.
- Replaying a game from its recorded actions gives resume, tests, the agent eval harness and, later, anonymized play data from the same thing.
