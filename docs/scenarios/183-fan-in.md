# Scenario 183: fan-in

**Status:** draft. To be reviewed after scenario 28 works end to end.

| | |
|---|---|
| Pattern | 183, fan-in (AMLworld HI-Small) |
| Bank | Germany Bank #18 (dataset name), bank ID 23. Home currency EUR. |
| N | 10 days |
| Cash-out day *k* | 8. A winning SAR must be filed by the end of day 7. |
| Pattern visibility | 100%. 6 hops into one of the launderer's two accounts on days 5–8. 4 are visible by day 7. The thinnest signal of the three. |
| Laundering signal | One or two new senders a day on days 5–8, each paying once (€1.3k–16k), on top of a stable regular income. |
| Baselines | Pass on every SAR day (2–7) for all five baselines. |

## Clients

### A · decoy: cash-heavy
- **ID:** `80060C420@23`, 2 accounts, 55 transactions
- **Name:** Feinkost Arvanitis & Brandt
- **Category:** Greek delicatessen (two partners)
- **Activity:** outgoing payments only, every day including weekends.
  - To one Greek account: €50,491 by cheque, €14,298 in cash and €4,065 by card.
  - To an Italian supplier: €2,643 by cheque.
- **Why it fits:** daily purchases from a supplier in Greece, partly cash on delivery. Seven days a week fits food retail. Income is banked elsewhere.
- **Alternatives:** a taverna paying its Greek wholesaler; a market stall buying from a growers' co-op.
- **Misconception:** "Lots of cash means suspicious."

### B · decoy: foreign currency (also cash)
- **ID:** `80062CD40@23`, 1 account, 247 transactions
- **Name:** Lindqvist & Haas Frischdienst
- **Category:** fresh herbs and citrus distributor
- **Activity:**
  - **In:** every day, one Finnish account pays €9,864 by cheque and €6,922 in cash.
  - **Out:** about 20 small regular payments a day to many suppliers, plus a few large one-off transfers.
  - **Foreign:** shekel conversions and shekel payments.
- **Why it fits:** one big retail customer and many small suppliers. Israel is a major exporter of herbs and citrus, which explains the shekels.
- **Alternatives:** a medical-supplies distributor; a contract caterer for one corporate canteen.
- **Misconception:** "Foreign currency means suspicious."

### C · decoy: cash-heavy
- **ID:** `80062E840@23`, 1 account, 254 transactions
- **Name:** Agrarhandel Kröger
- **Category:** animal feed and grain merchant
- **Activity:**
  - Fixed daily payments: €580,847 by cheque to a German account and €37,619 to an Austrian one.
  - About €5.9M in cash payments, the most in the scenario.
  - Mostly weekdays. Small income.
- **Why it fits:** a standing contract with a mill. Paying farmers in cash is traditional in agriculture.
- **Alternatives:** a timber merchant; a heating-oil distributor.
- **Misconception:** "Lots of cash means suspicious." In the spike, this client was labelled the foreign-currency decoy, but it trades only in EUR.

### D · decoy: high volume
- **ID:** `800754130@23`, 2 accounts, 45 transactions
- **Name:** Stadtwerke Kellerbach GmbH
- **Category:** municipal energy utility
- **Activity:** on day 1, 8 incoming transfers total €2.5 billion. After that, only small regular payments.
- **Why it fits:** day 1 is the 1st of the month, when utilities collect direct debits through a few payment processors.
- **Alternatives:** an insurer collecting monthly premiums; a telecom provider.
- **Misconception:** "High volume means suspicious."

### E · LAUNDERER
- **ID:** `80075AF50@23`, 2 accounts, 47 transactions (6 laundering)
- **Name:** Zahnarztpraxis Dr. Lena Vogt
- **Category:** dental practice
- **Cover activity:**
  - Weekdays only.
  - Every night around 02:00, one account at the same bank pays €17,498 by card and €59,277 by cheque.
  - Small daily payments: €760 to a US account (practice software) and to an Italian lab supplier.
- **Laundering:** 6 incoming transfers on days 5–8, each from a new sender and each paying once (€1.3k–16k), into the second account.
- **Why this cover:** an ordinary small domestic business. Its weekday overnight settlements are its baseline. The new one-off senders are a change against that baseline, though they could pass for patient or insurer payments. This is the hardest of the three.
- **Alternatives:** an independent pharmacy; a sole-practitioner architect paid by one main client.

### F · decoy: burst of new senders (day 9, after the SAR deadline)
- **ID:** `80098DAD0@23`, 1 account, 57 transactions
- **Name:** Tagungsbüro Brenner & Sohn GmbH
- **Category:** conference organiser
- **Activity:** almost silent, then on day 9, 53 one-off incoming transfers of about €2.6k each.
- **Why it fits:** a registration deadline. Everyone pays on the same day, and the money stays put.
- **Alternatives:** a sports club's annual renewals; a coach-tour operator collecting balances.
- **Misconception:** "Many senders in a day means fan-in." It only matters for a player who hasn't filed by day 9. Before that, F is a quiet client.

## Open items for review
- Names, categories, bank display names, and open dates, as in scenario 28.
