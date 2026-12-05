# Fixture: expected values, worked out by hand

The tests for `crates/game` and `crates/server` assert against these numbers. They are worked out by hand from `v1.json`, never by running the code under test (DECISIONS.md, Verification). If the fixture changes, redo this file by hand first.

## Setup

- *k* = 4: play runs days 1–3, SARs can be filed at the end of day 2 or 3, and the cash-out (`t36`) is at 00:40 on day 4.
- Launderer: **C** (Fixture School of Motoring). Decoys: A (cash), D (burst of senders), E (foreign currency), F (high volume). B is a quiet individual.
- Weekdays: day 1 Thursday, day 2 Friday, day 3 Saturday, day 4 Sunday.
- USD per unit: GBP 1.25, EUR 1.1, AUD 0.7, USD 1.0.
- Rules from DECISIONS.md "Contract (M0)": money in uses the amount received, money out the amount paid, both in USD. A transaction with both sides in the same client's accounts (`t26`, `t31`, `t35`) counts as neither, and its counterparty isn't a new counterparty. `t29` (B pays A) is money out for B and money in for A.

## Client cards

Every client has a description and one "Word on the street" line: a rumour, not evidence, of about the same weight for each client, the launderer included. None describes anything in the transactions.

| Client | Word on the street |
|---|---|
| A | Regulars swear the owner pays the Saturday staff cash in hand. |
| B | Neighbours say Robin was seen leaving a card game with a thick envelope. |
| C | Pupils say the instructor will knock a bit off for cash. |
| D | Fans whisper that the chairman's loans to the club never get paid back. |
| E | Word is the owner spends more time in Australia than in the shop. |
| F | Staff gossip that the owner was looked at by the taxman years ago. |

## Content checks (scenario lint)

The fixture passes every content check:

- 6 clients, A to F.
- 4 decoys (A, D, E, F), each with a misconception and an explanation; at least 2 are needed.
- No blank text: every client's description and word on the street, all 38 references, and the names of all 18 public external accounts and the hidden one (`acc_h_u1`).
- Laundering visible before day *k* = 4: `t06` on day 1, then `t18`, `t19` (day 2), `t26`, `t27` (day 3). Only `t35` and `t36` are on day 4.
- No dataset IDs: no "#" followed by digits in any string, and no nine-hex-digit word starting `80`. The closest is `acc_x_r2`'s routing number `021000000`, which starts `02`.

## Released transactions

| Through day | Transactions | Count |
|---|---|---|
| 1 | t01–t09 | 9 |
| 2 | t01–t22 | 22 |
| 3 | t01–t34 | 34 |
| 4 (debrief only) | t01–t38 | 38 |

Same-minute order: `t30` and `t31` are both at 12:00 on day 3; the transaction ID breaks the tie.

## Daily totals (USD)

Net flow is money in minus money out, summed from day 1.

| Client | Day | Money in | Money out | Net flow | Worked out |
|---|---|---|---|---|---|
| A | 1 | 125 | 1,250 | −1,125 | in t08 £100; out t01 £1,000 |
| A | 2 | 125 | 1,250 | −2,250 | in t21; out t10 |
| A | 3 | 150 | 1,250 | −3,350 | in t33 £100 + t29 £20; out t23 |
| A | 4 | 125 | 1,250 | −4,475 | in t38; out t37 (debrief only) |
| B | 1 | 2,500 | 0 | 2,500 | in t04 £2,000 |
| B | 2 | 0 | 0 | 2,500 | quiet day, still a point (no gaps) |
| B | 3 | 0 | 1,025 | 1,475 | out t28 £800 + t29 £20 |
| B | 4 | 0 | 0 | 1,475 | |
| C | 1 | 1,187.5 | 0 | 1,187.5 | in t05 £50 + t06 £900 |
| C | 2 | 2,437.5 | 0 | 3,625 | in t17 £50 + t18 £1,200 + t19 £700 |
| C | 3 | 62.5 | 2,200 | 1,487.5 | in t30 £50; out t27 €2,000; t26 internal |
| C | 4 | 0 | 1,500 | −12.5 | out t36 $1,500; t35 internal (debrief only) |
| D | 1 | 0 | 0 | 0 | quiet day |
| D | 2 | 2,500 | 0 | 2,500 | in t13–t16, 4 × £500 |
| D | 3 | 0 | 0 | 2,500 | t31 internal (club to ground fund) |
| D | 4 | 0 | 0 | 2,500 | |
| E | 1 | 625 | 700 | −75 | in t07 £500; out t03 A$1,000 |
| E | 2 | 625 | 700 | −150 | in t20; out t12 |
| E | 3 | 625 | 700 | −225 | in t32; out t25 |
| E | 4 | 0 | 0 | −225 | |
| F | 1 | 125,000 | 2,500 | 122,500 | in t09 £100,000; out t02 £2,000 |
| F | 2 | 125,000 | 2,500 | 245,000 | in t22; out t11 |
| F | 3 | 125,000 | 2,500 | 367,500 | in t34; out t24 |
| F | 4 | 0 | 0 | 367,500 | |

## First appearance of each counterparty, per client

| Client | Counterparty account | First day |
|---|---|---|
| A | acc_x_flour | 1 |
| A | acc_x_cards | 1 |
| A | acc_b1 (client B) | 3 |
| B | acc_x_employer | 1 |
| B | acc_x_landlord | 3 |
| B | acc_a1 (client A) | 3 |
| C | acc_x_booking | 1 |
| C | acc_x_s1 | 1 |
| C | acc_x_s2 | 2 |
| C | acc_x_s3 | 2 |
| C | acc_x_r1 | 3 |
| C | acc_x_r2 | 4 (debrief only) |
| D | acc_x_b1, acc_x_b2, acc_x_b3, acc_x_b4 | 2 |
| E | acc_x_tours | 1 |
| E | acc_x_holcards | 1 |
| F | acc_x_power | 1 |
| F | acc_x_collect | 1 |

C's own account (`t26`, `t35`) and D's second account (`t31`) are never counterparties.

## External counterparties in the view

| Through day | New external accounts | Total |
|---|---|---|
| 1 | flour, power, tours, employer, booking, s1, holcards, cards, collect | 9 |
| 2 | b1, b2, b3, b4, s2, s3 | 15 |
| 3 | r1, landlord | 17 |
| 4 (debrief only) | r2 | 18 |

`acc_x_collect` is at the player's own bank but isn't a client, so it shows as external. `acc_h_u1` (hidden hop) never appears in a game view.

## The state machine on the fixture

| Path | Result |
|---|---|
| Day 1 | `sar_candidates` empty; only End day and Give up |
| SAR on C at the end of day 2 or 3 | Ended: caught, last day = the filing day |
| SAR on D at the end of day 2 | Playing day 3, banner "D innocent", 1 SAR left, candidates A, B, C, E, F |
| …then a SAR on A at the end of day 3 | Ended: out of SARs (two wrong SARs), last day 3 |
| …then a SAR on C at the end of day 3 | Ended: caught, last day 3 |
| …then End day 3 | Ended: money gone, last day 3 |
| First SAR wrong at the end of day 3 | Ended: money gone, last day 3 (no extra day) |
| End day 1, 2 and 3 with no SAR | Ended: money gone, last day 3 |
| Give up on any day | Ended: gave up, last day = that day |
| SAR on day 1, on D after D was cleared, on "Z", or any action after the end | Rejected (`422`), nothing stored |

Versions: each applied action adds 1; a new game is version 0.

## Leak markers

Every hidden text in the fixture carries a `[leak:…]` marker: the typology text, the launderer text, the walkthrough, the decoy explanations, the verdict lines, the hidden account's name and its bank's name, and the reference of `t36`. The leak test checks:

- No response while the game is playing contains `[leak:`, the launderer's role, `cash_out`, or the ID of a transaction or account first seen after the current day (on day *d*: any `t` with day > *d*; `acc_x_r2`; `acc_h_u1`).
- The response that ends the game contains only the verdict marker for its own outcome (e.g. `[leak:verdict-caught]`), and no other marker.
- Only the debrief contains the rest.

## Heuristic baselines

`scenario-baselines` ranks the clients on each SAR day (days 2 and 3), using days 1 to *d* (DECISIONS.md, A5). A client's transactions are those on its tab: either side in one of its accounts, each counted once, so `t26` and `t31` count once for C and D, and `t29` counts for both A and B. Volume and cash are the USD value of the amount paid (so `t26` is £1,800 = $2,250, not €2,000). A counterparty is the other account, when it isn't the client's own, so `t26` and `t31` have none. Foreign means a currency other than GBP on either side. One-off counts the client's transactions with a counterparty whose (counterparty, amount paid to the cent) pair appears in no other of its transactions, the spike's `oneoff_txn`. On the fixture every repeated counterparty repeats its amount too, so the count equals the number of counterparties seen once. With `t21` changed to £120, A has 2 one-offs on day 2 (`t08`, `t21`) and 2 on day 3 (`t21`, `t29`).

| Client | Day | Volume | Cash | Counterparties | Foreign | One-off | Worked out |
|---|---|---|---|---|---|---|---|
| A | 2 | 2,750 | 2,500 | 2 | 0 | 0 | t01, t10 £1,000 cash; t08, t21 £100; flour and cards twice each |
| A | 3 | 4,150 | 3,750 | 3 | 0 | 1 | + t23 £1,000 cash, t33 £100, t29 £20; acc_b1 once |
| B | 2 | 2,500 | 0 | 1 | 0 | 1 | t04 £2,000 |
| B | 3 | 3,525 | 0 | 3 | 0 | 3 | + t28 £800, t29 £20; employer, landlord, acc_a1 once each |
| C | 2 | 3,625 | 0 | 4 | 0 | 3 | t05, t17 £50, t06 £900, t18 £1,200, t19 £700; s1–s3 once, booking twice |
| C | 3 | 8,137.5 | 0 | 5 | 2 | 4 | + t26 £1,800, t27 €2,000, t30 £50; r1 once; t26 and t27 in EUR |
| D | 2 | 2,500 | 0 | 4 | 0 | 4 | t13–t16 £500 each, b1–b4 once each |
| D | 3 | 3,750 | 0 | 4 | 0 | 4 | + t31 £1,000 (internal, no counterparty) |
| E | 2 | 2,650 | 0 | 2 | 2 | 0 | t03, t12 A$1,000; t07, t20 £500 |
| E | 3 | 3,975 | 0 | 2 | 3 | 0 | + t25 A$1,000, t32 £500 |
| F | 2 | 255,000 | 250,000 | 2 | 0 | 0 | t09, t22 £100,000 cash; t02, t11 £2,000 |
| F | 3 | 382,500 | 375,000 | 2 | 0 | 0 | + t34 £100,000 cash, t24 £2,000 |

Who each baseline picks (every client tied at the top):

| Baseline | Day 2 | Day 3 |
|---|---|---|
| Highest volume | F | F |
| Most cash | F | F |
| Most unique counterparties | C, D | C |
| Most foreign currency | E | E |
| Most one-off counterparties | D | C, D |

With C as the launderer the fixture fails three times: most unique counterparties on day 2 (tied with D) and day 3, and most one-off counterparties on day 3 (tied with D). B is never at the top, so the fixture with B as launderer passes every baseline. F is at the top for volume and cash on both days.
