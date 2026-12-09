# Backlog: M1 playtest findings and what comes next

Findings from the first manual playtest of the M1 app (fixture and scenario 28, on a phone), mapped onto the plan in DECISIONS.md, "Implementation plan (step 4)". Rulings still live in DECISIONS.md. This file holds work items and open questions; an item that becomes a ruling moves there.

Priority: correct first, then improve.

## 1. Playtest results

| Case | Result | Notes |
|---|---|---|
| Money gone: play to the end with End day alone | ✅ | |
| Money gone: one wrong SAR mid-game, then End day only | ✅ | |
| Money gone: wrong SAR on the last day (*k* − 1) | ✅ | The verdict screen says what the SAR found and lists the SARs (P0.1, done). |
| Caught: SAR on the launderer | ✅ | |
| Caught: wrong SAR on day 2, right SAR on the last day | ✅ | |
| Out of SARs: two wrong SARs on consecutive days | ✅ | |
| Out of SARs: two wrong SARs with a day between | ✅ | |
| Gave up: on day 1, after a wrong SAR, on the last day | ✅ | Give up button with a confirm (P0.2); `web/e2e/giveup.spec.ts`. |
| Refresh, quit and reopen | ✅ | A refresh keeps the hash route; a cold reopen restores the last route, open tab included (P1.4). |
| Someone else's game from another device | ✅ | `404` by design: the case list, with "This game no longer exists." (P1.6). |
| Same game in a new tab | ✅ | |
| Discard game mid-game (dev mode) | ✅ | |

### Second pass

Cases from the first pass's gaps and from earlier PRs' "Not verified" sections.

| Case | Result | Notes |
|---|---|---|
| Day 1: no File SAR on any client | ✅ | |
| After a wrong SAR: the client's tab is faded, "Cleared", with no File SAR | ✅ | |
| SAR form: Cancel, then End day | ✅ | Nothing filed; no banner. |
| SAR with an empty or spaces-only reason | ✅ | Debrief says "No reason given." |
| Correct SAR on the last day | ⚠️ | Verdict says only "Caught"; no near miss (ruled; M2 item). |
| Verdict glosses on scenario 28 (every verdict has one; the fixture has none) | ✅ | |
| Two tabs: End day in A, then End day in B | ✅ | B redraws to A's day; one day passes. |
| Two tabs: a SAR in A, then a SAR on a different client (or the same one, now cleared) in B | ✅ | B's SAR is refused as stale (`412`); B redraws and says its SAR wasn't applied (P0.5, `web/e2e/stale.spec.ts`). |
| Double tap Confirm in the SAR form | ✅ | One SAR. |
| Start the same case in two tabs at once | ✅ | Both on one game. |
| Discard in two tabs | ✅ | The second says "Couldn't discard: …". |
| Discard in A, then act in B | ✅ | The case list, with "This game no longer exists." (P1.6). |
| Back after End day, from the verdict and the debrief | ✅ | Back goes to the case list (P1.5). |
| Debrief URL while playing | ✅ | Opens the game instead (P1.7). |
| Briefing URL of an ended game | ✅ | |
| Play partway, deploy, reopen | ✅ | Same game, same day. |
| `http://` URL | ✅ | Redirects to `https://`. |
| Skipped: reason over 500 characters (with LLM feedback), a client's empty day, fast double tap on End day (not reproducible by hand; the app ignores a tap while one is in flight, and server tests cover the rest), airplane mode, lock and background (same mechanism as the stale case), identity (private window, cleared data, iOS home screen), display (landscape, long names, large amounts) | — | |

## 2. Invariants

| Invariant | Status | Where |
|---|---|---|
| Every shown transaction has one of the client's accounts on one side | Covered | Lint `transactions_touch_a_client` (`crates/scenario/src/lint.rs`, test `a_transaction_between_two_external_accounts_is_refused` in `crates/scenario/tests/lint.rs`), run on every deployed file by the admin repository's gate; extraction (`crates/extract/tests/select.rs`, `visible_transactions_touch_a_client_account_on_days_1_to_k_in_row_order`); per tab (`web/src/game/clients.test.ts`, `web/e2e/tabs.spec.ts`). |
| Transaction IDs are unique | Covered | Lint `ids_unique`, test `duplicate_ids_are_refused`. |
| Day *d*'s release is a prefix of day *d* + 1's | Covered | Property test in `crates/game/tests/visibility.rs`. |
| An action is applied at most once | Covered | `Idempotency-Key` and `If-Match` (server action tests, double tap). |
| No two transactions are identical apart from their ID | Covered | Lint `rows_distinct` (`crates/scenario/src/lint.rs`, tests `a_transaction_identical_to_another_apart_from_its_id_is_refused` and neighbours in `crates/scenario/tests/lint.rs`). Scenario 28 passes. |
| A client tab lists each of its client's released transactions exactly once, on any day | Covered | The release holds each transaction of days 1 to *d* once (`crates/game/tests/visibility.rs`, `through_day_N_the_release_is_…` and the file-order property test); each tab lists each of its client's once and nothing else, on every day of the fixture (`web/src/game/clients.test.ts`). |

## 3. Items

### P0: correctness (M1 polish, before M2)

Give up and the full case list are M2 items in the plan, pulled forward here.

1. **Verdict after a SAR that ended the game.** The verdict screen says what the last SAR found ("Your SAR on X came back clean"), above the verdict line, and lists the SARs. Data: the view's `sars`. Playwright test for the last-day wrong SAR. Done.
2. **Give up button**, at any point in play, with a confirm. Playwright test `web/e2e/giveup.spec.ts`. Done.
3. **Finished case on the case list:** "See debrief" in place of Resume (M2's full case list: not started, resume, see debrief). Done.
4. **Invariant tests** from §2: the duplicate-row lint rule and the per-tab exactly-once property test. Done.
5. **Say when an action was refused as stale.** On a `412`, redraw as now and add a notice: "This game moved on in another tab. Your {action} wasn't applied.", on the day view and on the verdict screen. Playwright test `web/e2e/stale.spec.ts`. Done.

### P1: cheap clarity fixes

All done, one Playwright test each in `web/e2e/clarity.spec.ts`.

1. **Bank label in the briefing and on the case list:** "Your bank: Barkleys (United Kingdom)", not "Barkleys, United Kingdom".
2. **USD equivalents in the table.** Already sent on every transaction (`usd_paid`, `usd_received`); display only.
3. **Same-account transactions labelled.** Scenario 28 has 34: sweeps in one currency (`reinvestment`) and currency conversions. Noted under the recipient in the table's To column: "(same account)", or "(their other account)" between two of one client's accounts; the row's currencies show a conversion. Explaining them in the info tab is M2.
4. **Restore the screen on a cold reopen:** remember the last route in local storage and restore it when the app opens with no hash. Same PR: the active client tab goes in the hash.
5. **Back from the day view goes to the case list:** the day view opens by replacing the briefing in history, not adding to it. Moot once the briefing is a pop-up (M2).
6. **A game that's gone:** a `404` on an action or a load goes to the case list with "This game no longer exists". Dev mode only today (discard); later, games deleted after 180 days of inactivity.
7. **Debrief URL while playing:** a `409` (`game_in_progress`) replaces the route with the game's screen.

### M2: features (already planned; order within M2)

1. **Theme first:** colour tokens, dark by default ("mysterious" look), so M2's graph and chart are built on it rather than restyled.
2. **Deterministic debrief:** replaces `DebriefStub` (reveal, highlighted laundering transactions, flow graph, walkthrough, decoys, SAR timeline). With it, the **near miss** on a last-day win (ruled): the ended view needs the last playable day, so the verdict can say the catch came just in time.
3. **Visualizations:** counterparty graph, money-in/out and net-flow chart, day slider, grouping, first-appearance and muted markers. The table gets a header per day (latest day first, each day in time order is already the default).
4. **Primer, info tab, About:** the Help page holds the text, short bullets in folded sections behind a menu: getting started (how to play, reading a transaction), strategy (red flags, traps, tips), learn more (glossary, payment formats, patterns, how the game differs from a real bank, future extensions) and acknowledgments. Done. Next: the briefing as a dismissible pop-up over day 1 instead of its own screen, with the primer in it the first time and help reopenable over any screen.
5. **LLM feedback** and the **agent eval harness**, as planned.

### Realism tracker

Real-world AML mechanisms and where the game stands on each. The Help page's "How this differs from a real bank" and "Future extensions" follow this table.

| Mechanism | In the game | Status |
|---|---|---|
| Seeing only your own bank's side of a payment | Yes | Core rule (PRD §3.1). |
| Payment references and counterparty names, unverified | Yes | DESIGN.md §5.1. |
| SAR as a report of suspicion, any number, no answer from the FIU | Simplified: an accusation, two per game, answered the next morning | Kept for the game loop and learning; stated in Help. |
| KYC, CDD, EDD (expected activity from onboarding) | No | Extension: conflicts with "profiles carry no signal" (DECISIONS.md, Out of scope). |
| CTR and structuring | No; listed as a future extension | Extension with per-country rules (DECISIONS.md, Cash). |
| Transaction-monitoring alerts | No, on purpose | "Tools, not answers" (PRD §3.3). |
| Sanctions screening, PEPs | No | Not proposed: AMLworld has no names or lists to screen. |
| Information sharing between banks (e.g. 314(b)) | No | Extension: SAR propagation to other banks (DESIGN.md §9). |
| Freezing or blocking payments | No | Out of scope (PRD §6). |
| Tipping off | No | Nothing in the game reaches the client. |
| Case notes and a structured SAR narrative (who, what, when, why) | No | Idea: per-client notes kept on the device, and prompts in the SAR reason box. |

### Housekeeping (independent, any time)

- **Rename both repositories** to the app's name. GitHub redirects old names and deploy keys survive a rename. Update `.github/workflows/deploy.yml` (the admin repository becomes an Actions variable, e.g. `vars.ADMIN_REPO`, not a hardcoded name), `web/package.json`, `CLAUDE.md`, `docs/DESIGN.md`. A new Fly app name means a new Fly app; keep the current one unless wanted.

## 4. Open questions

- **Transactions per client per day.** Proposal: at most 5 per client per day, picked at random. Against it: DECISIONS.md rules "grouping, not truncation; nothing is dropped"; baselines, lint and the walkthrough's hand-checked numbers assume every player sees the same rows; and on busy days a random cap would often drop laundering, since it is a large share of the launderer's rows. No regulator publishes an upper bound on laundering transactions per day: typologies are defined by shape and timing, not counts. Suggested path: build M2's grouping (one row per counterparty, repeats collapsed), judge it in a phone playtest, and if it's still too much, thin rows in the admin repository's scenario config, so the cut is deterministic and frozen into a new scenario version, never per game.

- **Days the client already holds ("last day seen").** Today every response carries the whole view (ruled in DECISIONS.md, Architecture): resume and refresh get everything, and the browser already holds every released day, which is what the graph and day slider draw from. The proposal keeps that for a cold load and lets a client that's still in the session send the last day it holds (e.g. `?since=d`, or on End day), so the server sends only the newer days' transactions with the rest of the view.
  - Pros: smaller responses during play, which matters more once the app is native and on mobile data, and with bigger scenarios or longer games.
  - Cons: reopens a ruling; the client merges days into what it holds, so a cache bug shows the wrong data; every path that returns a view (End day, File SAR, the `412` view, a replayed `Idempotency-Key`'s stored response, `ETag`) has to say whether it's whole or partial; more tests. Gain today is small: scenario 28's largest whole view is about 15 KB compressed.
  - When: not before M2's graph and slider exist, since they define what the client holds.
