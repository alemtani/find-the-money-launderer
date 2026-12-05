import type { ReactNode } from "react";
import type { GameView } from "../api/generated/GameView";
import { accountName, formatAmount, formatPayment, formatTime } from "../format";

/** The case header, the day (or the verdict once the game ends), the actions and the table. */
export function DayView({ view, actions }: { view: GameView; actions: ReactNode }) {
  const { status } = view;
  return (
    <main>
      <p className="inline-row">
        <a href="#/">Your cases</a>
        <span>
          {view.case.title} · {view.case.bank_name}
        </span>
      </p>
      {status.state === "playing" ? (
        <div className="inline-row">
          <h2>
            Day {status.day} · {capitalise(status.weekday)}
          </h2>
          <span>{status.sars_left === 1 ? "1 SAR left" : `${status.sars_left} SARs left`}</span>
        </div>
      ) : (
        <>
          <h2>{status.verdict.text}</h2>
          {status.verdict.gloss !== null && <p>{status.verdict.gloss}</p>}
        </>
      )}
      {actions}
      <TxnTable view={view} />
    </main>
  );
}

export function EndDayButton({ onEndDay, disabled }: { onEndDay: () => void; disabled: boolean }) {
  return (
    <button onClick={onEndDay} disabled={disabled}>
      End day
    </button>
  );
}

/** Every released transaction: the latest day first, in time order within a day. */
export function TxnTable({ view }: { view: GameView }) {
  // The server sends (day, minute, ID) order; a stable sort on day alone keeps it within a day.
  const latestDayFirst = [...view.transactions].sort((a, b) => b.day - a.day);
  return (
    <div className="table-scroll">
      <table>
        <caption>Transactions</caption>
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
          {latestDayFirst.map((t) => (
            <tr key={t.id}>
              <td>{t.day}</td>
              <td>{formatTime(t.minute)}</td>
              <td>{accountName(view, t.from)}</td>
              <td>{accountName(view, t.to)}</td>
              <td className="amount">{formatAmount(t.amount_paid, t.currency_paid)}</td>
              <td className="amount">{formatAmount(t.amount_received, t.currency_received)}</td>
              <td>{formatPayment(t.format)}</td>
              <td>{t.reference}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function capitalise(word: string): string {
  return word.charAt(0).toUpperCase() + word.slice(1);
}
