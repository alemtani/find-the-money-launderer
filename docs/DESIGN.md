# Design (PRD §10 step 3): single player

**Status:** draft 1, the foundation. It covers the player journey, requirements and edge cases. **Architecture isn't written yet.** It comes next, after we discuss the state-machine approach. Everything here is built around scenario 28 (`docs/scenarios/28-gather-scatter.md`). Phase 2 (multiplayer) is out of scope.

Where this draft differs from the PRD or DECISIONS.md, it says so in §5 (Pivots). Nothing in §5 is ruled yet.

## 1. Goals

1. Help people get better at spotting laundering: real red flags vs. things that only look suspicious.
2. Longer term (the multiplayer motive, context only): anonymized play data shows which patterns players catch and miss, which can feed detection work. Phase 1 builds nothing for this, but it shouldn't make it hard later (see §6).

## 2. The player journey, illustrated with scenario 28

Six clients at UK Bank #29: **A** The Primrose Tea Rooms, **B** The Wheatsheaf (pub), **C** Ashworths (department store), **D** J. Hartree School of Motoring (the launderer, hidden), **E** Brackenmoor Athletic FC, **F** Wattlebird Travel. N = 10 days, hidden cash-out day k = 8.

| # | Step | What the player sees and does | Scenario 28 example |
|---|---|---|---|
| 1 | **Start** | A random scenario is picked (only one for now). Story briefing, then the skippable 60-second primer (PRD §3.7). | "Word is that one of your six clients is washing money for a syndicate. Find them before the money's gone." You can only see transactions that touch your bank. |
| 2 | **Day 1** | Six client tabs. Per client: counterparty graph, transaction table (grouped by counterparty, expandable), money-in/out chart. **No actions except "End day."** | Primrose pays the same account £12,967 cash and £3,884 card. Hartree takes about £1,100 in lesson fees and a few payments from senders at other banks. Everything is new on day 1, so nothing stands out. |
| 3 | **Day 2** | Same view. Counterparties seen before are muted; first appearances are marked. A day slider shows any earlier day (view only). Two actions: **File SAR** or **End day**. | Primrose, Wheatsheaf and Ashworths repeat yesterday exactly. Hartree has more one-off senders, each from a different bank. Brackenmoor gets one £821,287 cheque. |
| 4 | **Days 3–5** | Same. | Day 4: Hartree starts paying out to new recipients in EUR, USD, CAD and CNY. Day 5: Hartree pays out €2.5M, **and** Brackenmoor receives 42 one-off transfers from 22 banks (£2.4M). That's the trap. |
| 5 | **File a SAR** | Pick a client from a dropdown and optionally say why. Confirm. The day ends and the next day loads. | End of day 5: SAR on Brackenmoor, reason "42 new senders in one day, looks like fan-in." |
| 6 | **Wrong SAR** | Next morning: a red banner says the client isn't the launderer. 1 SAR left. Their tab stays visible but faded and marked *Cleared*, and they leave the SAR dropdown. | Day 6: "Brackenmoor Athletic FC is clean. 1 SAR left." |
| 7 | **Game ends** | No next day. A verdict screen with a short, British-flavoured line, then the debrief. | End of day 6: SAR on Hartree, reason "strangers paying in once, then money going abroad." Verdict: **"Nicked."** (Filed on day 8 or later: **"Done a runner. The money left at 01:16 on day 8."**) |
| 8 | **Debrief** | The deterministic part shows at once; tailored feedback fills in when the LLM call returns (see §5 P4). | Reveal Hartree and day 8. Flow graph: 12 senders → Hartree → 13 recipients. Day-by-day "when you could have noticed." Your SARs: Brackenmoor (day 5, wrong) with feedback on your fan-in reasoning: one day, and the money stayed put. Hartree (day 6, right). Decoy explanations for A, B, C, E, F. |
| 9 | **After** | Rate the case and leave feedback (optional). **Retry** this case, or **New case** (random). | |

### How a game can end

| Trigger | Result | Verdict line (placeholder) |
|---|---|---|
| SAR on the launderer, filed on day ≤ k − 1 (≤ 7) | Win | "Nicked." |
| SAR on the launderer, filed on day ≥ k (≥ 8) | Loss: too late | "Done a runner." |
| Second SAR on an innocent client | Loss: out of SARs | "Wrong 'un, twice." |
| End of day 10 with no correct SAR | Loss: got away | "Scot-free, and laughing." |
| Player gives up | Loss: gave up | "Fair play for trying." |

A correct **first** SAR also ends the game, and a SAR filed on day 10 resolves without a "next day." The game keeps running past day 7 even though a win is no longer possible. That's intended: k stays hidden.

## 3. Requirements

### Functional
1. The journey in §2, with the end states in the table above.
2. **Primer and briefing:** a skippable intro at the start, and both reachable at any time (info tab).
3. **Resume:** leaving and coming back returns you to the same day and state.
4. **Restart** the current case, and **give up** (go straight to the debrief). Both ask to confirm.
5. **Day slider:** look at any earlier day's view. It's view only; you can't act on a past day.
6. **Debrief** as in PRD §3.6, plus a day-by-day walkthrough (§5 P5) and per-SAR tailored feedback when reasons were given.
7. **Feedback** on the case and the product, at the end (§5 P9).
8. Scenario picked at random from the available set.

### Non-functional
1. **Fast:** any day loads in under 1 s. (The data is tiny: scenario 28 has about 740 transactions in total.)
2. **Durable:** a game survives refresh, closing the tab and a server restart (PRD §5).
3. **Isolated:** each player's game is separate, keyed by an unguessable ID. No game can see or change another.
4. **Hidden information never reaches the browser** before the debrief: the launderer, labels, k, future days. This includes tampered URLs (asking for day 9 on day 4 returns nothing new).
5. **Mobile first:** playable on a phone (tabs, graph, table).
6. **Bounded LLM use:** one call per game at most, only when reasons were given, never repeated on refresh, with reason length capped.

### Out of scope
Auth, accounts, history across games, recommendations, choosing or rating scenarios from a library, difficulty tiers, multiplayer.

## 4. Edge cases

| Case | Behaviour |
|---|---|
| Refresh, quit and come back | Resume the same screen (game ID in a cookie). |
| Server restarts mid-game | Resume. Games are in durable storage. |
| Cookie cleared, or a different device | The game is lost; start a new one. Accepted without auth. (Possible: a "resume link" with the game ID.) |
| Same game open in two tabs | Each action carries the day it was taken on. A stale action is rejected ("this game moved on in another tab") instead of filing a second SAR or skipping a day. |
| Double click on "End day" or "File SAR" | Same mechanism; only the first counts. |
| SAR on day 1, on a cleared client, or on an unknown client | Not offered in the UI and rejected by the server. |
| SAR on the launderer on day 8 (= k) | Too late, loss. |
| SAR on day 10 | Resolves straight to the verdict. |
| Ending every day without filing | After day 10: "got away," debrief. |
| Restart mid-game | New game of the same scenario; the old one is abandoned. See §5 P6. |
| LLM call fails or times out | The deterministic debrief shows anyway, with "tailored feedback unavailable" and a retry. |
| Refresh while feedback is generating | No second call; the page picks up the same pending result. |
| Huge or hostile reason text | Capped length; treated as data in the prompt; output must only reference the scenario's facts. |
| Scenario file updated while a game is in progress | A game is pinned to the scenario version it started on. |
| Revisiting a finished game | Shows the same stored debrief. |

## 5. Pivots: where I'd change the brain dump (or the PRD)

**P1. Business labels on transactions** (e.g. "beer delivery," "loan repayment"). *Conflicts with PRD §3.3, "no memos and no purpose field."* The risk is that labels become the answer key:
- If only the explainable payments get labels, the launderer's strangers are the only unlabeled rows.
- If every row gets a label, including cover memos on the laundering ("lesson fees" on a €2.5M payment), the memo becomes the clue instead of the pattern. That's realistic (real payment references exist), but it changes what the game teaches, and it's a lot of authoring.

*Recommendation:* no memos in v1. Get the mental model from the client header instead (category plus one line, e.g. "tea room: afternoon tea, cakes and scones"). Optionally let players label counterparties themselves ("bakery?"). Keep cover memos as an extension idea.

**P2. "Diff from yesterday" highlighting.** A strict day-over-day diff is noisy: Hartree's lesson fees and Primrose's dairy payments skip weekends, so they'd flash as "gone" and "new" every few days. *Recommendation:* mark **first appearances** (already ruled) and mute counterparties that aren't active today. That keeps the real signal (new, once-only counterparties) without the noise.

**P3. When the game ends.** The brain dump has the second SAR as the end case. A correct first SAR ends it too, and a SAR on day 10 has no next day. Covered in §2's table.

**P4. Debrief loading.** An LLM call has no knowable duration, so a true progress bar isn't possible. *Recommendation:* show the deterministic debrief immediately (verdict, reveal, graph, timeline, decoys) and fill in the tailored-feedback section when it arrives, with a spinner there only. Nobody waits on a blank screen, and games with no reasons skip the wait entirely.

**P5. "Walk me through how I could have spotted it."** Good idea, and not just for give-ups. *Recommendation:* an authored, day-by-day "analyst's notebook" in each scenario file (day 2: strangers paying once; day 4: money going abroad; ...), shown in every debrief and most prominent after a loss or give-up. It's deterministic, so it's reviewed with the debrief text before freeze. It adds a little authoring work to scenario freeze.

**P6. Restart is a loophole.** Restarting after a wrong SAR gives you a fresh pair of SARs while you already know one client is clean. Without auth we can't stop it, and it only cheats yourself. *Recommendation:* allow it, and show "attempt 2" in the debrief. The agent eval never restarts.

**P7. Caching the debrief.** Agreed, and it simplifies further. The deterministic debrief is a pure function of (scenario version, SAR history), so it's never "generated," only rendered. The LLM runs only when reasons exist, and its result is stored on the game, so a refresh or resume never calls it again. A cache shared across games would almost never hit, because free text is unique. Not worth building.

**P8. Creative debrief narration.** Flavour goes in **authored, reviewed** text. The LLM stays grounded in the scenario's facts (PRD §3.6). The flavour also has to match the typology: "paid £10M for a £2M stadium" is trade-based laundering (overpaying for an asset), not gather-scatter. For Hartree it's more like "a driving instructor who suddenly had strangers paying in, then wired €2.5M abroad."

**P9. End-of-game feedback.** It's new, and PRD §9 lists analytics as out of scope. *Recommendation:* a small, anonymous form (rating plus free text, tagged with scenario version and game ID), recorded as a DECISIONS ruling so it doesn't creep into analytics.

**P10. The story briefing.** Two constraints:
- Use a fictional syndicate, not a real nationality or organized-crime group.
- **The briefing must carry no signal**, same as profiles. "Overheard down the pub" would point at the Wheatsheaf.

The London angle ("money-laundering capital of the world") fits scenario 28's UK bank well and can live in the briefing text. Each scenario gets its own briefing field, so this doesn't block anything.

**P11. Scenario versions.** A game records the scenario ID and version it started on, so editing a scenario never breaks a game in progress (§4).

## 6. What the architecture must satisfy (for the next round)

Not decided yet. These are the constraints it has to meet:
- Authoritative game state on the server. The browser gets rendered views of visible data only (axum + htmx).
- A small, explicit set of game states and legal actions per state: intro, playing (day d, SARs left, cleared clients), resolving the debrief, finished.
- **Game state vs. view state:** the open tab, slider position and open dialogs are view state. They belong in the URL or the browser, not in the game.
- Durable per-game storage that survives restarts.
- Easy to replay a game from its recorded actions. That gives resume, tests, the agent eval harness and, later, anonymized play data from the same thing.
