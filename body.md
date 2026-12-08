## Review guide

Worth reading:
- `web/src/route.ts:56-83`: `useRoute` now stores the last route on every arrival and restores it when the app opens with no hash; `go` takes `{ replace, notice }` and sets state itself (`pushState`/`replaceState` fire no `hashchange`). Only Back, Forward and links go through `hashchange`, and they clear the notice.
- `web/src/screens/redirect.ts`: the one place that maps a failure to a redirect (`404` → case list + notice, `game_in_progress` → the game). `LoadError.tsx` follows it on load; `useAction.ts` follows it on an action.
- `web/src/format.ts:39-52`: `usdEquivalent` and `ownAccountLabel`. Display only, from view data.

Skim or skip: prop plumbing in `App.tsx`, `GameScreen.tsx`, `Briefing.tsx`, `DebriefScreen.tsx`, `CaseList.tsx`; `DayView.tsx` (open tab comes from props now; `Amount` cell).

Size: about 240 lines of non-test code, 503 lines of diff in all, so within budget.

## What and why

All seven items in `docs/BACKLOG.md` §3 "P1: cheap clarity fixes", in one PR:

1. Briefing and case list: "Your bank: Fixture Bank (United Kingdom)".
2. Every non-USD amount shows the server's `usd_paid` / `usd_received` under it ("≈ US$1,250.00").
3. Transactions that never leave the client are labelled in the To column: "Own account: conversion" or "Own account: sweep" within one account, "Own account: transfer" between two of the client's accounts (the fixture's `t31`, a case the backlog didn't name).
4. The last route, open tab included (`#/games/<id>/clients/<client>`), is stored in local storage and restored on a cold open with no hash. A tab switch replaces the history entry, so Back doesn't step through tabs.
5. Start day 1 replaces the briefing in history, so Back from the day view goes to the case list.
6. A `404` on a load or an action goes to the case list with "This game no longer exists." This also covers someone else's game opened on another device, which used to show "Couldn't load this game: not found".
7. The debrief URL of a game still playing (`409 game_in_progress`) replaces the route with the game.

## Verification

### Red

New unit tests, run before the code existed: 10 failed, all for the intended reason.
```
FAIL src/screens/redirect.test.ts: Cannot find module './redirect'
FAIL src/format.test.ts > usdEquivalent > …: usdEquivalent is not a function   (×2)
FAIL src/format.test.ts > ownAccountLabel > …: ownAccountLabel is not a function   (×4)
FAIL src/route.test.ts > the open client tab > is part of the game route: expected { screen: 'cases' } to deeply equal { screen: 'game', …(2) }
FAIL src/route.test.ts > startHash > …: startHash is not a function   (×3)
```
Expected values come from the fixture by hand (USD per unit: GBP 1.25, EUR 1.1, AUD 0.7). For example, `t26` is £1,800 = $2,250 paid and €2,000 = $2,200 received.

### Green

- `npm run typecheck`: clean.
- `npm test`: 55 passed.
- `npm run e2e`: 54 passed, phone and desktop. That includes the new `e2e/clarity.spec.ts` (one test per item) and `play.spec.ts`, which now expects the USD line on `t01`.
- `clarity.spec.ts --repeat-each 3`: 42 passed.

### Refactor

`useLoaded` now keeps the failure itself (`cause`) beside its message, so `LoadError` can act on what the failure was. The `useRoute` notice handling went through one rework during green: the first version relied on `hashchange`, and StrictMode's double effect cleared the notice. Nothing further after green.

### Mutants

Not applicable: no Rust changes.

### Visual evidence

| Item | Phone | Desktop |
|---|---|---|
| P1.1 Case list bank label | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-1-case-list-bank-phone.png" width="240"> | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-1-case-list-bank-desktop.png" width="480"> |
| P1.1 Briefing bank label | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-1-briefing-bank-phone.png" width="240"> | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-1-briefing-bank-desktop.png" width="480"> |
| P1.2 USD equivalents | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-2-usd-phone.png" width="240"> | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-2-usd-desktop.png" width="480"> |
| P1.3 Own account: conversion (t26) | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-3-own-account-conversion-phone.png" width="240"> | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-3-own-account-conversion-desktop.png" width="480"> |
| P1.3 Own account: transfer (t31) | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-3-own-account-transfer-phone.png" width="240"> | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-3-own-account-transfer-desktop.png" width="480"> |
| P1.4 Cold reopen restores day 2, Test Travel tab | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-4-cold-reopen-phone.png" width="240"> | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-4-cold-reopen-desktop.png" width="480"> |
| P1.5 Back from the day view → case list | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-5-back-to-cases-phone.png" width="240"> | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-5-back-to-cases-desktop.png" width="480"> |
| P1.6 Action on a discarded game → case list + notice | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-6-gone-on-action-phone.png" width="240"> | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-6-gone-on-action-desktop.png" width="480"> |
| P1.7 Debrief URL while playing → the game | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-7-debrief-while-playing-phone.png" width="240"> | <img src="https://raw.githubusercontent.com/alemtani/find-the-money-launderer/pr-evidence/claude/magical-tesla-88wqmo/p1-7-debrief-while-playing-desktop.png" width="480"> |

### Not verified

- Scenario 28's 34 same-account rows (it lives in the private repository). Only the fixture's `t26`, `t31` and `t35` were checked.
- A real phone, iOS home-screen mode, and a cold reopen after local storage is cleared (that case falls back to the case list, as before).

---
_Generated by [Claude Code](https://claude.ai/code)_
