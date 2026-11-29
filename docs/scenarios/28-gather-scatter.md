# Scenario 28: gather-scatter

**Status:** draft, awaiting review of the debrief text. Names, categories and the client set are provisionally agreed. This is the scenario to build end to end.

| | |
|---|---|
| Pattern | 28, gather-scatter (AMLworld HI-Small) |
| Bank | UK Bank #29, bank ID 211 (dataset names are kept as display names). Home currency GBP. |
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
  - There's one £261,891 wire on day 2.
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
- **Cover activity:** about £1,100 each weekday (£251 by card and £841 by cheque) from one booking platform. There are also two one-off payments on day 1 from one bank (£3,406 in cash and £10,996 by ACH) that aren't labelled laundering.
- **Laundering:**
  - **Days 1–4:** 12 inflows of £692–£15,094 (about £90k in total), each from a different bank, each sender paying once.
  - **Days 4–8:** payments to new recipients, mostly in EUR, USD, CAD and CNY, including one €2.5M payment.
  - **Currency conversions:** each foreign payment comes with a conversion within its own account.
- **Why this cover:** an ordinary small domestic business (DECISIONS.md). Strangers sending hundreds or thousands of pounds, followed by payments abroad, are out of character. That makes "a change against its own baseline" the lesson.
- **Alternatives:** a dog groomer; a mobile hairdresser.

### E · decoy: burst of new senders (day 5)
- **ID:** `800BF7B00@211`, 3 accounts, 53 transactions
- **Name:** Brackenmoor Preparatory School
- **Category:** independent primary school
- **Activity:**
  - Almost silent, then on day 5, 42 one-off incoming transfers from 22 banks (median about £19k, total about £2.4M).
  - One £821,287 cheque on day 2.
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

## Debrief text (draft)

Player-facing wording for the deterministic part of the debrief (PRD §3.6). Every claim below is checked against the scenario data. Nothing says money went out "in similar amounts" (DECISIONS.md).

### Typology: gather-scatter
> **Gather-scatter.** Money is gathered into one account from many unrelated senders, then scattered out to many unrelated recipients. Each sender and each recipient appears only once, so no single payment looks large or unusual. Together they move money through the account and break the trail back to where it came from.

**Debrief graph:** all 25 pattern hops touch J. Hartree's account, so this scenario has no hops hidden at other banks. The graph shows 12 senders → J. Hartree → 13 recipients. Where the senders' money came from, and where the recipients sent it next, isn't in the data, and the debrief says so.

### The launderer: J. Hartree School of Motoring (cash-out on day 8)
> **What was normal:** about £1,100 each weekday from one booking platform, in lesson fees. Nothing else.
>
> **What changed:**
> - **Days 1–4:** 12 strangers each paid in once, between £692 and £15,094, each from a different bank. None of them paid again.
> - **From day 4:** the money started going out, to 13 new recipients, each paid once, mostly in foreign currencies (euros, US dollars, Canadian dollars, yuan). The largest was €2.5 million on day 5.
> - **Day 8 (cash-out):** the last payment went out at 01:16.
>
> **Why it's a red flag:** a driving instructor with a steady, small income suddenly had strangers paying in and then paid out to strangers abroad. None of these counterparties came back. Far more went out (about £2.35 million) than came in from those senders (about £90k), so the money came from somewhere this bank couldn't see.
>
> **When it was visible:** strangers paying once were visible from day 2, and payments abroad from day 4. A SAR at the end of any day from 4 to 7 would have been well grounded and in time.

### Decoys

Each decoy uses the PRD §3.6 form: "This looked suspicious because ___, but it isn't really a red flag here because ___."

**A · Hollins & Webb Family Butchers.** Misconception: "Lots of cash means suspicious."
> This looked suspicious because Hollins & Webb paid out about £13,000 in cash every day. But it isn't really a red flag here: the cash went to the same supplier, in the same amount, every day from day 1. That's how a butcher buys stock from abattoirs and farmers. Cash alone isn't the problem. A change in the pattern would be.

**B · R. Okafor Building Services.** Misconception: "Lots of cash means suspicious."
> This looked suspicious because Okafor regularly paid in cash and made large payments every day. But it isn't really a red flag here: the payments went to the same builders' merchant, in the same amounts, every day, and the cash matches paying a crew. Steady, repeated payments to known counterparties are what a working business looks like.

**C · Barraclough Cash & Carry.** Misconception: "High volume means suspicious."
> This looked suspicious because Barraclough moved by far the most money: about $1.4 billion. But it isn't really a red flag here: it all came from one regular payer, every day from day 1 to day 10, and nothing about the pattern changed. Some businesses just move a lot of money. Size isn't the signal. Change is.

**E · Brackenmoor Preparatory School.** Misconceptions: "Lots of new counterparties means laundering" and "many senders in a day means fan-in."
> This looked suspicious because on day 5, 42 senders the school had never seen before each paid once, about £2.4 million in total. But it isn't really a red flag here: it happened on one day, the day autumn-term fees were due, and the money stayed in the account. Laundering arrives as a trickle over several days and moves on. A one-day burst that sits still is an event, not a scheme.

**F · Wattlebird Cellars Ltd.** Misconception: "Foreign currency means suspicious."
> This looked suspicious because nearly all of Wattlebird's transactions were in Australian dollars, not pounds. But it isn't really a red flag here: it was that way from day 1, with the same Australian suppliers every day. That's normal for a merchant that buys Australian wine. Foreign currency matters when it's new for a client, like J. Hartree's sudden payments abroad, not when it's how the business has always worked.

## Open items for review
- The debrief text above.
- Account open dates: generate them deterministically between 2009 and 2021, with the launderer neither newest nor oldest.
- Names and categories may get more suggestions later. Both cash decoys stay unless playtests show they make the case too obvious.
