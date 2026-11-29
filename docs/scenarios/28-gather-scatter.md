# Scenario 28: gather-scatter

**Status:** draft. Reviewed first; this is the scenario to build end to end.

| | |
|---|---|
| Pattern | 28, gather-scatter (AMLworld HI-Small) |
| Bank | UK Bank #29 (dataset name), bank ID 211. Home currency GBP. |
| N | 10 days |
| Cash-out day *k* | 8. A winning SAR must be filed by the end of day 7. First SAR possible at the end of day 2. |
| Pattern visibility | 100%. All 25 hops touch the launderer's account. Pattern days 1–8. |
| Laundering signal | 12 one-off inflows from different banks on days 1–4, then 13 one-off outflows, mostly non-GBP, on days 4–8. 24 laundering transactions are visible by day 7. |
| Baselines | Pass on every SAR day (2–7) for all five baselines. |

## Clients

### A · decoy: cash-heavy
- **ID:** `800BBEEE0@211`, 1 account, 100 transactions
- **Name:** Hollins & Webb Family Butchers
- **Category:** butcher and farm shop
- **Activity:** outgoing payments only.
  - Every day, it pays one account the same amounts: £12,967 in cash and £3,884 by card.
  - On weekdays, it pays another account £4,627 in cash and £6,497 by cheque.
  - There's one large wire on day 2.
  - It receives a £130 cheque every day.
- **Why it fits:** daily stock bought from an abattoir and from livestock farmers, where cash is still common. The wire is new refrigeration equipment. Income is banked elsewhere.
- **Alternatives:** a greengrocer buying at the wholesale market; a pub buying from a brewery.
- **Misconception:** "Lots of cash means suspicious."

### B · decoy: cash-heavy
- **ID:** `800BC6790@211`, 1 account, 137 transactions
- **Name:** R. Okafor Building Services
- **Category:** building contractor
- **Activity:**
  - Every day, it pays one account the same amounts: £20,845 by cheque, £15,660 by card, a £979 wire and £199 by ACH.
  - Small daily income (£378 by card and £526 by cheque).
  - About $90k in cash payments over the window.
- **Why it fits:** materials bought on account from a builders' merchant, and labourers paid in cash.
- **Alternatives:** a landscaping contractor; a joinery workshop.
- **Misconception:** "Lots of cash means suspicious." Open question: two cash decoys may be one too many. B could become filler.

### C · decoy: high volume
- **ID:** `800BC71B0@211`, 1 account, 161 transactions
- **Name:** Barraclough Cash & Carry
- **Category:** wholesale grocer
- **Activity:**
  - Every day, one account pays in large cash and cheque deposits plus card income. About $1.4B over the window, the most in the scenario.
  - Outgoing payments are small and regular.
- **Why it fits:** daily takings banked in bulk. Cash in, cheques in and card in are what wholesale retail looks like.
- **Alternatives:** an independent supermarket; a fuel-station forecourt.
- **Misconception:** "High volume means suspicious."
- **Data quirk:** the payer is one of the very large "Oasis Thrift" accounts flagged in the spike. C itself has no laundering labels anywhere.

### D · LAUNDERER
- **ID:** `800BCB2F0@211`, 1 account, 56 transactions (25 laundering)
- **Name:** J. Hartree School of Motoring
- **Category:** driving instructor (self-employed)
- **Cover activity:** about £1,100 a day (£251 by card and £841 by cheque) from one booking platform, and nothing else.
- **Laundering:**
  - **Days 1–4:** inflows of about £700–15k, each from a different bank, each sender paying once.
  - **Days 4–8:** payments to new recipients, mostly in EUR, USD, CAD and CNY, including one €2.5M payment.
  - **Currency conversions:** each foreign payment comes with a conversion within its own account.
- **Why this cover:** an ordinary small domestic business (DECISIONS.md). Strangers sending hundreds or thousands of pounds, followed by payments abroad, are out of character. That makes "a change against its own baseline" the lesson.
- **Alternatives:** a dog groomer; a mobile hairdresser.

### E · decoy: burst of new senders (day 5)
- **ID:** `800BF7B00@211`, 3 accounts, 53 transactions
- **Name:** Brackenmoor Preparatory School
- **Category:** independent primary school
- **Activity:**
  - Almost silent, then on day 5, 42 one-off incoming transfers averaging about £20k each.
  - One £1.06M cheque on day 2.
  - Nothing goes out after the burst.
- **Why it fits:** day 5 is the Monday when autumn-term fees fall due. The cheque is a building contract. The 3 accounts are fees, payroll and building fund.
- **Alternatives:** a holiday-let agency collecting season balances; a tour operator collecting balances for a group trip.
- **Misconception:** "Lots of new counterparties means laundering" and "many senders in a day means fan-in." It's one day, and the money stays put.

### F · decoy: foreign currency
- **ID:** `800CBB820@211`, 10 accounts, 232 transactions
- **Name:** Wattlebird Cellars Ltd
- **Category:** wine merchant specialising in Australian wine, 10 UK branches
- **Activity:**
  - Almost everything is in Australian dollars.
  - Fixed daily payments go to accounts at several Australian banks and to accounts at this bank.
  - Large cash payments out.
- **Why it fits:** buying from Australian wineries in their own currency. One account per branch explains the 10 accounts.
- **Alternatives:** the UK arm of an Australian outdoor-clothing brand; a travel agency paying Australian tour operators.
- **Misconception:** "Foreign currency means suspicious."

## Open items for review
- Names and categories above.
- Bank display names. The dataset's bank names use real countries and cities ("UK Bank #29", "Oasis Thrift"). Should they become imaginary names too? Currency would still show where money goes.
- Whether to keep both cash decoys (A and B).
- Account open dates: generate them deterministically between 2009 and 2021, with the launderer neither newest nor oldest.
- Decoy explanations for the debrief, to draft after the profiles are agreed.
