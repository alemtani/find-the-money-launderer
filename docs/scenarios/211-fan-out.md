# Scenario 211: fan-out

**Status:** draft. To be reviewed after scenario 28 works end to end.

| | |
|---|---|
| Pattern | 211, fan-out (AMLworld HI-Small) |
| Bank | Japan Bank #8 (dataset name), bank ID 9679. Home currency JPY. |
| N | 10 days |
| Cash-out day *k* | 9. A winning SAR must be filed by the end of day 8. |
| Pattern visibility | 100%. 16 outgoing hops on days 6–9. 11 are visible by day 8. |
| Laundering signal | From day 6, one-off payments to new recipients abroad (CNY, INR, RUB, AUD, EUR, USD), far larger than the client's income. |
| Baselines | Pass on every SAR day (2–8) for all five baselines, after swapping in C (see below). The spike's set failed "most foreign currency" on days 6–8 under the home-currency definition. |

## Clients

### A · decoy: many counterparties (new ones that become regulars)
- **ID:** `800A403A0@9679`, 9 accounts, 207 transactions
- **Name:** Izakaya Hanabi
- **Category:** a partnership running 9 izakaya (Japanese pub-restaurants)
- **Activity:**
  - Money both in and out.
  - Bursts of new counterparties on days 1 and 4, which then recur every day.
  - Large regular payments every evening to one account, in four payment formats.
- **Why it fits:** one account per branch, many suppliers, card takings. A branch opening on day 4 explains the 18 new counterparties, which then become regulars.
- **Alternatives:** a regional bakery chain; a group of hair salons.
- **Misconception:** "Lots of new counterparties means laundering." They recur, unlike the launderer's.

### B · decoy: high volume
- **ID:** `800A5DAA0@9679`, 1 account, 54 transactions
- **Name:** Morimoto Sekiyu
- **Category:** wholesale fuel distributor
- **Activity:**
  - On weekdays, it pays one account the same amounts: ¥7.7B by cheque, ¥916M by ACH and ¥1.4M by card.
  - Small income.
- **Why it fits:** a standing daily supply contract with a refinery.
- **Alternatives:** a rice wholesaler paying its agricultural co-op; a steel stockholder paying a mill.
- **Misconception:** "High volume means suspicious."

### C · decoy: foreign currency (swapped in)
- **ID:** `800A60A40@9679`, 1 account, 76 transactions
- **Name:** Washi Studio Mitsuba
- **Category:** handmade paper goods, sold through an overseas online marketplace
- **Activity:**
  - Two small USD payments every day ($19.52 by cheque and $69.01 by card) to one foreign account.
  - Yen converted to USD within its own account.
  - Domestic card and cash income.
- **Why it fits:** daily marketplace and seller fees paid in USD.
- **Alternatives:** an English-conversation school paying a curriculum licence per lesson; a translation agency paying for overseas software.
- **Misconception:** "Foreign currency means suspicious." It's small, regular and to the same payee every day.
- **Replaces** `800A5D9E0@9679` (near-$10k cash), which no longer targets anything now that CTR is gone.

### D · LAUNDERER
- **ID:** `800A61040@9679`, 1 account, 116 transactions (16 laundering)
- **Name:** Kissa Komorebi
- **Category:** neighbourhood coffee shop
- **Cover activity:**
  - **Out:** the same four small payments every day to one supplier (¥4.6k–18.5k in cash, cheque, card and ACH).
  - **In:** about ¥50k a day in card and cash takings from one processor.
- **Laundering:**
  - **Days 6–9:** 16 one-off payments to new recipients abroad in six currencies, about $450–18,500 each (USD equivalent).
  - **Currency conversions:** each payment comes with a conversion within its own account.
  - **Size:** the payments are far larger than the shop's income.
- **Why this cover:** an ordinary small domestic business. Foreign payments far beyond the shop's takings are out of character.
- **Alternatives:** a hair salon; a small bookshop.

### E · decoy: cash-heavy
- **ID:** `800A61C40@9679`, 1 account, 64 transactions
- **Name:** Maruyama Suisan
- **Category:** wholesale fish buyer
- **Activity:** every day at midnight, it pays one account the same amounts: ¥5.5M in cash, ¥9.2M by cheque, ¥4.4M by ACH and ¥1.5M by card. The most cash in the scenario.
- **Why it fits:** early-morning fish auctions with daily settlement, partly in cash.
- **Alternatives:** a produce-market middleman; a freight company paying drivers' daily expenses.
- **Misconception:** "Lots of cash means suspicious."

### F · decoy: burst of new senders (day 3)
- **ID:** `800A7D920@9679`, 3 accounts, 41 transactions
- **Name:** Tanaka Farm
- **Category:** family rice farm
- **Activity:** almost silent, then on day 3, 23 one-off incoming transfers of about ¥200k–300k each.
- **Why it fits:** September is the new-rice harvest, and customers pay for pre-ordered sacks on the order deadline. The 3 accounts are farm, tax reserve and household.
- **Alternatives:** a cram-school (juku) teacher collecting monthly fees; a pottery instructor collecting term fees.
- **Misconception:** "Many senders in a day means fan-in."

## Open items for review
- Names, categories, bank display names, and open dates, as in scenario 28.
