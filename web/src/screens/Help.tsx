// What the game is, how to play, the words it uses, and where its data comes from. Static text,
// the same for every case: it gives away nothing about any one of them (DECISIONS.md, Track C).
import type { ReactNode } from "react";

const SECTIONS = [
  ["about", "About this game"],
  ["how-to-play", "How to play"],
  ["reading", "Reading a transaction"],
  ["red-flags", "Red flags vs. traps"],
  ["glossary", "Glossary"],
  ["real-world", "Real-world terms not in this game"],
  ["differences", "How this differs from a real bank"],
  ["data", "Data and credit"],
] as const;

type SectionId = (typeof SECTIONS)[number][0];

function title(id: SectionId): string {
  return SECTIONS.find(([s]) => s === id)![1];
}

function Section({ id, children }: { id: SectionId; children: ReactNode }) {
  return (
    <section aria-labelledby={id}>
      <h2 id={id}>{title(id)}</h2>
      {children}
    </section>
  );
}

/** The words on screen, as a list of term and meaning. */
function Terms({ terms }: { terms: [string, string][] }) {
  return (
    <dl className="terms">
      {terms.map(([term, meaning]) => (
        <div key={term}>
          <dt>{term}</dt>
          <dd>{meaning}</dd>
        </div>
      ))}
    </dl>
  );
}

export function Help() {
  // The app's routes live in the hash, so the contents scroll rather than link to `#id`.
  const scrollTo = (id: SectionId) => document.getElementById(id)?.scrollIntoView();
  return (
    <main className="help">
      <p className="inline-row">
        <button onClick={() => history.back()}>Back</button>
        <a href="#/">Your cases</a>
      </p>
      <h1>Help</h1>
      <nav aria-label="Contents">
        <ul className="contents">
          {SECTIONS.map(([id, name]) => (
            <li key={id}>
              <button className="link" onClick={() => scrollTo(id)}>
                {name}
              </button>
            </li>
          ))}
        </ul>
      </nav>
      <About />
      <HowToPlay />
      <Reading />
      <RedFlags />
      <Section id="glossary">
        <Terms terms={GLOSSARY} />
        <h3>Payment formats</h3>
        <Terms terms={FORMATS} />
        <h3>Laundering patterns</h3>
        <p>
          Laundering has three stages: <strong>placement</strong> (getting dirty money into the
          banks), <strong>layering</strong> (moving it around until its source is hard to trace) and{" "}
          <strong>integration</strong> (spending it as if it were clean). Layering leaves shapes in
          the data:
        </p>
        <Terms terms={PATTERNS} />
      </Section>
      <Section id="real-world">
        <p>
          Words you'll meet in real anti-money-laundering work. None of these is part of the game.
        </p>
        <Terms terms={REAL_WORLD} />
      </Section>
      <Differences />
      <Data />
    </main>
  );
}

function About() {
  return (
    <Section id="about">
      <p>
        A practice game for spotting money laundering in transaction data. You're a banker with six
        clients, and one of them is laundering money for a criminal syndicate. Day by day you read
        what moves through their accounts, and you report the one you suspect before the money is
        gone.
      </p>
      <p>
        The skill it trains is the one real analysts use: learn what normal looks like for each
        client, notice when something stops fitting, and say clearly why. Nothing in the game scores
        or ranks your clients for you. You have the transactions and your judgement.
      </p>
      <p>
        At the end of every case, won or lost, the debrief shows who it was, the laundering
        payments, the money's whole route (including the parts other banks saw), why the innocent
        clients looked suspicious but weren't, and feedback on the reasons you gave.
      </p>
    </Section>
  );
}

function HowToPlay() {
  return (
    <Section id="how-to-play">
      <h3>You're the banker</h3>
      <p>
        Six clients bank with you. Exactly one is laundering money. Each client has a tab with a
        short profile and every transaction that touches their accounts with you.
      </p>
      <h3>You only see your own bank</h3>
      <p>
        You see a payment when one side of it is one of your clients. What happens at other banks,
        before the money reaches you or after it leaves, is out of sight. Real banks work the same
        way.
      </p>
      <h3>One day at a time</h3>
      <p>
        Read the day, then press <strong>End day</strong> for the next one. On day 1 everyone is
        new, so nothing can stand out yet: patterns show up over several days. The launderer will
        cash out at some point and the money will be gone. You aren't told when, so catch them as
        early as you can.
      </p>
      <h3>Filing a SAR</h3>
      <p>
        From the end of day 2 you can file a SAR (suspicious activity report) on one client at the
        end of a day. Filing one ends the day. You get two in the whole game. You can say why you
        suspect them; nothing reads it during the game, and the debrief gives you feedback on it.
      </p>
      <p>
        The answer comes the next morning. If it's the launderer, you've caught them. If not, that
        client is cleared and you have one SAR fewer. A wrong SAR with none left ends the game, and
        so does the money going out before you catch them.
      </p>
      <h3>Giving up</h3>
      <p>
        You can give up at any time; the case ends as not caught and you go to the debrief. Each
        case is played once: after the debrief you know the answer.
      </p>
    </Section>
  );
}

function Reading() {
  return (
    <Section id="reading">
      <p>A made-up example, laid out as in a client's tab:</p>
      <div className="table-scroll">
        <table>
          <caption>Example transaction</caption>
          <thead>
            <tr>
              <th>Day</th>
              <th>Time</th>
              <th>From</th>
              <th>To</th>
              <th>Paid</th>
              <th>Received</th>
              <th>Format</th>
              <th>Reference</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td>3</td>
              <td>09:14</td>
              <td>Penny Lane Bakery</td>
              <td>Hollis Flour Mills</td>
              <td className="amount">
                £1,240.00<span className="sub">≈ US$1,550.00</span>
              </td>
              <td className="amount">
                £1,240.00<span className="sub">≈ US$1,550.00</span>
              </td>
              <td>ACH</td>
              <td>INV 2210 FLOUR</td>
            </tr>
          </tbody>
        </table>
      </div>
      <Terms terms={FIELDS} />
    </Section>
  );
}

const FIELDS: [string, string][] = [
  ["Day and time", "When the payment went through. Weekends are days like any other."],
  [
    "From and To",
    "Who paid and who was paid. One side is always your client. The other is a counterparty: " +
      "another of your clients, or someone at your bank or another bank. A note under the name " +
      "means the money stayed with your client: (same account), or (their other account).",
  ],
  [
    "Paid and Received",
    "The amount that left and the amount that arrived, each in its own currency. They differ " +
      "when the currency was converted. Under each is its rough value in US dollars, so you can " +
      "compare amounts in different currencies.",
  ],
  ["Format", "How the money moved: see Payment formats in the glossary."],
  [
    "Reference",
    "The short text the payer typed. The bank doesn't check it, so it says what the payer " +
      "claims, not what happened.",
  ],
];

function RedFlags() {
  return (
    <Section id="red-flags">
      <p>
        A red flag is rarely one payment. It's a change in how a client behaves, and it gets
        stronger when several of these come together.
      </p>
      <h3>Red flags</h3>
      <ul>
        <li>
          <strong>A change against the client's own normal.</strong> Compare each client with their
          own earlier days, not with the other clients.
        </li>
        <li>
          <strong>New counterparties who pay once and never return,</strong> especially many of
          them, from many different banks.
        </li>
        <li>
          <strong>Money that moves on.</strong> What comes in soon goes out again, to new places,
          and little of it stays.
        </li>
        <li>
          <strong>It lasts.</strong> The change carries on over several days rather than being a
          one-day spike.
        </li>
      </ul>
      <h3>Traps: suspicious-looking, often innocent</h3>
      <ul>
        <li>
          <strong>High volume.</strong> Some businesses just move a lot of money.
        </li>
        <li>
          <strong>Lots of cash.</strong> Pubs, cafés and market stalls take cash every day. Large
          cash is routine for them.
        </li>
        <li>
          <strong>Many counterparties.</strong> A shop or a club deals with lots of people. What
          matters is whether they're regulars.
        </li>
        <li>
          <strong>A burst of new senders on one day.</strong> A ticket sale, a fundraiser or a
          seasonal rush brings many one-off payers at once. One day isn't a pattern: ask whether it
          carries on and whether the money moves on.
        </li>
        <li>
          <strong>Foreign currency.</strong> Importers and travel firms pay abroad as a matter of
          course.
        </li>
        <li>
          <strong>Rumours.</strong> Word on the street is reputation, not evidence. Every client has
          some.
        </li>
      </ul>
      <p>
        Tip: the weekday is shown with each day. A business that trades seven days a week looks
        different from one that shuts at the weekend.
      </p>
    </Section>
  );
}

const GLOSSARY: [string, string][] = [
  ["AML", "Anti-money laundering: the rules and work that stop criminals' money being cleaned."],
  [
    "Money laundering",
    "Moving money from crime through the financial system until it looks like it came from " +
      "something legal.",
  ],
  ["Launderer", "The one client of your six whose activity includes laundering."],
  [
    "SAR",
    'Suspicious activity report. In this game, filing one means "I think this client is the ' +
      'launderer". You get two, from the end of day 2.',
  ],
  ["Cleared", "A client a SAR showed to be innocent. You can't file another SAR on them."],
  [
    "Cash-out",
    "When the launderer's scheme completes and the money is gone. The case ends that morning if " +
      "you haven't caught them.",
  ],
  ["Counterparty", "The other side of a payment: whoever your client paid or was paid by."],
  [
    "Word on the street",
    "A rumour about a client's reputation. Every client has one, and it isn't evidence.",
  ],
  [
    "Same account, their other account",
    "Money that never left your client: moved within one account (often a currency " +
      "conversion), or between two of their own accounts.",
  ],
];

const FORMATS: [string, string][] = [
  [
    "ACH",
    "An electronic bank transfer sent in batches (Automated Clearing House): the everyday way to " +
      "pay wages, bills and suppliers. The UK's versions are Bacs and Faster Payments.",
  ],
  [
    "Wire",
    "A single transfer from bank to bank, often across borders. Faster and dearer than ACH, so " +
      "used for larger or urgent payments.",
  ],
  ["Cheque", "A written order to the payer's bank to pay someone."],
  ["Cash", "Notes and coins paid in or taken out. The bank sees the amount and little else."],
  ["Credit card", "A card payment to a business."],
  ["Bitcoin", "A cryptocurrency payment, bought or sold through an exchange."],
  ["Reinvestment", "Money moved within a client's own account, such as a sweep into savings."],
];

const PATTERNS: [string, string][] = [
  ["Fan-in", "Many senders pay into one account."],
  ["Fan-out", "One account pays out to many recipients."],
  ["Gather-scatter", "Money fans in to one account, then fans out from it."],
  ["Scatter-gather", "Money is split across many accounts, then gathered into one."],
  ["Cycle", "Money passes through several accounts and comes back to where it started."],
  ["Stack", "Money passes through layer after layer of accounts."],
  ["Bipartite", "A group of senders pays a group of recipients."],
  ["Random", "Money hops from account to account with no fixed shape."],
];

const REAL_WORLD: [string, string][] = [
  [
    "KYC",
    "Know your customer: checking who a customer is when they join, and what activity to expect " +
      "from them. Analysts compare transactions with that. Here there's no expected activity, so " +
      "you compare each client with their own earlier days.",
  ],
  [
    "CDD and EDD",
    "Customer due diligence, and enhanced due diligence for higher-risk customers: the KYC " +
      "checks, kept up while the customer banks with you.",
  ],
  [
    "CTR",
    "Currency transaction report. In the US a bank automatically reports cash over $10,000 in a " +
      "day; other countries have their own rules. It's routine paperwork, not suspicion: large " +
      "cash alone isn't a reason for a SAR.",
  ],
  [
    "Structuring",
    "Splitting cash into smaller amounts to stay under a reporting limit. A crime in itself in " +
      "many countries.",
  ],
  [
    "FIU",
    "Financial intelligence unit: the national agency that receives SARs, such as FinCEN in the " +
      "US or the UK Financial Intelligence Unit in the National Crime Agency.",
  ],
  [
    "Tipping off",
    "Telling a customer they're suspected or reported. Illegal: the customer must not find out.",
  ],
  [
    "PEP",
    "Politically exposed person: someone in public office, or close to one, who gets extra " +
      "checks.",
  ],
  [
    "Sanctions screening",
    "Checking customers and payments against government lists of people and countries no one " +
      "may deal with.",
  ],
  [
    "Transaction monitoring",
    "Software rules that flag unusual payments for an analyst to review. Most alerts turn out " +
      "innocent. Here you get no alerts: you are the monitoring.",
  ],
];

function Differences() {
  return (
    <Section id="differences">
      <p>The game keeps what a bank really sees and simplifies the rest.</p>
      <ul>
        <li>
          <strong>Real:</strong> you see only payments that touch your bank, with the short,
          unchecked references a payer types.
        </li>
        <li>
          <strong>Simplified:</strong> a real SAR reports a suspicion; it doesn't accuse anyone, and
          a bank files one whenever it has grounds, with no limit. Here a SAR means "this is the
          launderer", and you get two.
        </li>
        <li>
          <strong>Simplified:</strong> a bank rarely hears what became of a SAR. Here you learn the
          next morning whether you were right, so you can learn from it.
        </li>
        <li>
          <strong>Simplified:</strong> here exactly one of six clients is laundering. In real life
          most clients you look into are innocent, and you never know how many aren't.
        </li>
        <li>
          <strong>Left out:</strong> KYC, cash reports (CTRs), sanctions screening, alerts, and
          freezing or blocking payments.
        </li>
      </ul>
    </Section>
  );
}

function Data() {
  return (
    <Section id="data">
      <p>
        The transactions come from IBM's AMLworld synthetic dataset (HI-Small), described in E.
        Altman et al.,{" "}
        <a href="https://arxiv.org/abs/2306.16424">
          "Realistic Synthetic Financial Transactions for Anti-Money Laundering Models"
        </a>
        , NeurIPS 2023. It's computer-generated, so no real person's payments are shown. The data is
        published on{" "}
        <a href="https://www.kaggle.com/datasets/ealtman2019/ibm-transactions-for-anti-money-laundering-aml">
          Kaggle
        </a>{" "}
        under the{" "}
        <a href="https://cdla.dev/sharing-1-0/">Community Data License Agreement – Sharing 1.0</a>,
        and the data the game shows is shared under the same licence.
      </p>
      <p>
        Names, banks, account numbers, references and the stories are invented for the game. Some
        names are parodies of well-known ones; none refers to a real person or business.
      </p>
    </Section>
  );
}
