# Scenario 28: gather-scatter

**Status:** profiles agreed (names, categories, cover stories). The debrief text is still a draft; it's reviewed before the scenario is frozen, not before design. Client IDs, data and baselines are unchanged. This is the scenario to build end to end.

| | |
|---|---|
| Pattern | 28, gather-scatter (AMLworld HI-Small) |
| Bank | UK Bank #29, bank ID 211 (dataset names are kept as display names). Home currency GBP. |
| Theme | British institutions: a tea room, a tied pub, an employee-owned department store, a driving school, a lower-league football club, a high-street travel agent. At most two food and drink clients. |
| N | 10 days |
| Cash-out day *k* | 8. A winning SAR must be filed by the end of day 7. First SAR possible at the end of day 2. |
| Pattern visibility | 100%. All 25 hops touch the launderer's account. Pattern days 1–8. |
| Laundering signal | 12 one-off inflows from different banks on days 1–4, then 13 one-off outflows, mostly non-GBP, on days 4–8. 24 laundering transactions are visible by day 7. |
| Baselines | Pass on every SAR day (2–7) for all five baselines. |

## Clients

### A · decoy: cash-heavy
- **ID:** `800BBEEE0@211`, 1 account, 100 transactions
- **Name:** The Primrose Tea Rooms
- **Category:** tea room (afternoon tea, cakes and scones)
- **Activity:** outgoing payments only.
  - Every day, it pays one account the same amounts: £12,967 in cash and £3,884 by card.
  - On weekdays, it pays another account £4,627 in cash and £6,497 by cheque.
  - There's one £261,891 wire on day 2.
  - It receives a £130 cheque every day.
- **Why it fits:** the daily cash and card payments go to the bakery that delivers its cakes and scones fresh every morning, seven days a week. The weekday payments are the dairy. The wire is a refurbishment of the tea room. Takings are banked elsewhere.
- **Alternatives:** a garden centre buying from a plant nursery; a fish and chip shop buying at the morning fish market.
- **Misconception:** "Lots of cash means suspicious."

### B · decoy: cash-heavy
- **ID:** `800BC6790@211`, 1 account, 137 transactions
- **Name:** The Wheatsheaf
- **Category:** pub (a tied house, tied to a pub company)
- **Activity:**
  - Every day, it pays one account the same amounts: £20,845 by cheque, £15,660 by card, a £979 wire and £199 by ACH.
  - Small daily income (£378 by card and £526 by cheque).
  - About $90k in cash payments over the window.
- **Why it fits:** a tied house leases its pub from a pub company and must buy its beer from it, so it pays the same company several times over: beer, rent and the tie. The cash pays bar staff and live music. The small income is function-room bookings; bar takings are banked elsewhere.
- **Alternatives:** a newsagent paying its newspaper wholesaler (cash for paper-round wages); a building contractor paying a builders' merchant.
- **Misconception:** "Lots of cash means suspicious." Two cash decoys stay unless playtests show they make the case too obvious (DECISIONS.md).

### C · decoy: high volume
- **ID:** `800BC71B0@211`, 1 account, 161 transactions
- **Name:** Ashworths
- **Category:** department store, employee-owned (a partnership in the John Lewis model)
- **Activity:**
  - Every day, one account pays in large cash and cheque deposits plus card income. About $1.4B over the window, the most in the scenario.
  - Outgoing payments are small and regular.
- **Why it fits:** each day's takings (cash, cheques and card) arrive in bulk from one collection account. That's what a large shop's banking looks like.
- **Alternatives:** a regional co-operative society banking its stores' takings; a wholesale cash and carry.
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
- **Why this cover:** an ordinary small domestic business (DECISIONS.md), and a British rite of passage in its own right. Strangers sending hundreds or thousands of pounds, followed by payments abroad, are out of character. That makes "a change against its own baseline" the lesson. It stays outside food and drink, so the theme doesn't cluster the launderer with the cash-heavy decoys.
- **Alternatives:** a chimney sweep; a piano tuner; a dog groomer.

### E · decoy: burst of new senders (day 5)
- **ID:** `800BF7B00@211`, 3 accounts, 53 transactions
- **Name:** Brackenmoor Athletic FC
- **Category:** lower-league football club
- **Activity:**
  - Almost silent, then on day 5, 42 one-off incoming transfers from 22 banks (median about £19k, total about £2.4M).
  - One £821,287 cheque on day 2.
  - Nothing goes out after the burst.
- **Why it fits:** day 5 is the Monday when executive-box and sponsorship renewals for the season fall due, so local businesses all pay at once. The cheque is a transfer fee. The 3 accounts are the club, the youth academy and the ground development fund. Brackenmoor is an invented town.
- **Alternatives:** a supporters'-trust-owned community club; an independent school collecting term fees.
- **Misconception:** "Lots of new counterparties means laundering" and "many senders in a day means fan-in." It's one day, and the money stays put.
- **Ruled:** the football club stays. It's there for fun, and it isn't on the high-risk list.

### F · decoy: foreign currency
- **ID:** `800CBB820@211`, 10 accounts, 232 transactions
- **Name:** Wattlebird Travel
- **Category:** high-street travel agent specialising in Australia, 10 branches
- **Activity:**
  - Almost everything is in Australian dollars.
  - Fixed daily payments go to accounts at several Australian banks and to accounts at this bank.
  - Large cash payments out.
- **Why it fits:** paying Australian tour operators, hotels and coach companies in their own currency. One account per branch explains the 10 accounts.
- **Alternatives:** an off-licence chain specialising in Australian wine; the UK arm of an Australian outdoor-clothing brand.
- **Misconception:** "Foreign currency means suspicious."
- **Open:** the large cash payments out have no cover story yet (the wine-merchant version didn't explain them either). Check what they look like in the data before freezing. Don't explain them as foreign-currency cash for customers: that makes it a bureau de change, which is a money-service business and high-risk.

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

**A · The Primrose Tea Rooms.** Misconception: "Lots of cash means suspicious."
> This looked suspicious because the Primrose paid out about £13,000 in cash every day. But it isn't really a red flag here: the cash went to the same supplier, in the same amount, every day from day 1. That's a tea room paying the bakery that delivers every morning. Cash alone isn't the problem. A change in the pattern would be.

**B · The Wheatsheaf.** Misconception: "Lots of cash means suspicious."
> This looked suspicious because the Wheatsheaf paid out in cash regularly and made large payments every day. But it isn't really a red flag here: the payments went to the same pub company, in the same amounts, every day. A tied pub buys its beer from, and pays its rent to, the company it's tied to, and the cash matches paying bar staff. Steady, repeated payments to known counterparties are what a working business looks like.

**C · Ashworths.** Misconception: "High volume means suspicious."
> This looked suspicious because Ashworths moved by far the most money: about $1.4 billion. But it isn't really a red flag here: it all came from one regular payer, every day from day 1 to day 10, and nothing about the pattern changed. A big department store just takes a lot of money. Size isn't the signal. Change is.

**E · Brackenmoor Athletic FC.** Misconceptions: "Lots of new counterparties means laundering" and "many senders in a day means fan-in."
> This looked suspicious because on day 5, 42 senders the club had never seen before each paid once, about £2.4 million in total. But it isn't really a red flag here: it happened on one day, the day box and sponsorship renewals were due, and the money stayed in the club's accounts. Laundering arrives as a trickle over several days and moves on. A one-day burst that sits still is an event, not a scheme.

**F · Wattlebird Travel.** Misconception: "Foreign currency means suspicious."
> This looked suspicious because nearly all of Wattlebird's transactions were in Australian dollars, not pounds. But it isn't really a red flag here: it was that way from day 1, with the same Australian suppliers every day. That's normal for a travel agent selling holidays in Australia. Foreign currency matters when it's new for a client, like J. Hartree's sudden payments abroad, not when it's how the business has always worked.

## Info tab notes (optional flavour)
Short asides the info tab can carry, none of them hints about this scenario's answer:
- **Tied house vs free house:** a tied pub must buy its beer from the brewery or pub company that owns or leases it. A free house can buy from anyone.
- **Employee ownership:** in the John Lewis model, the staff own the business through a trust and share the profits.

## Open items for review
- The debrief text (before freeze). Play now ends after day 7 (the single-deadline ruling), so the C decoy's "every day from day 1 to day 10" needs to become day 7, and every claim should only cite days 1–7 except the cash-out itself.
- Payment references and counterparty names for every transaction (ruled in; authored before freeze).
- F: a cover story for the large cash payments out.
- Account open dates: generate them deterministically between 2009 and 2021, with the launderer neither newest nor oldest. Note: a football club and a department store are plausibly much older than 2009, but these are account open dates, not founding dates.
