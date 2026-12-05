import { type ReactNode, useState } from "react";
import type { ClientView } from "../api/generated/ClientView";
import type { GameView } from "../api/generated/GameView";
import type { TxnView } from "../api/generated/TxnView";
import { accountName, formatAmount, formatPayment, formatTime } from "../format";
import { ClientCard } from "./ClientCard";
import { ClientTabs } from "./ClientTabs";
import { SarBanner } from "./SarBanner";
import { clientTransactions } from "./clients";

/** The case header, the day, the actions, the morning banner, the client tabs. `sarAction` gives
 * the open client's File SAR, if it can get one. */
export function DayView({
  view,
  actions,
  sarAction,
}: {
  view: GameView;
  actions: ReactNode;
  sarAction: (client: ClientView) => ReactNode;
}) {
  const { status } = view;
  // Which tab is open is display state: it survives End day, not a reload.
  const [openId, setOpenId] = useState(view.clients[0]?.id);
  const client = view.clients.find((c) => c.id === openId) ?? view.clients[0];
  return (
    <main>
      <p className="inline-row">
        <a href="#/">Your cases</a>
        <span>
          {view.case.title} · {view.case.bank_name}
        </span>
      </p>
      {status.state === "playing" && (
        <div className="inline-row">
          <h2>
            Day {status.day} · {capitalise(status.weekday)}
          </h2>
          <span>{status.sars_left === 1 ? "1 SAR left" : `${status.sars_left} SARs left`}</span>
        </div>
      )}
      {actions}
      <SarBanner view={view} />
      {client && (
        <>
          <ClientTabs
            clients={view.clients}
            cleared={view.cleared}
            open={client.id}
            onOpen={setOpenId}
          />
          <div role="tabpanel" id="client-panel" aria-labelledby={`tab-${client.id}`}>
            <ClientCard
              client={client}
              cleared={view.cleared.includes(client.id)}
              actions={sarAction(client)}
            />
            <TxnTable view={view} transactions={clientTransactions(view, client)} />
          </div>
        </>
      )}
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

/** The given transactions, the latest day first, in time order within a day. */
export function TxnTable({ view, transactions }: { view: GameView; transactions: TxnView[] }) {
  // The server sends (day, minute, ID) order; a stable sort on day alone keeps it within a day.
  const latestDayFirst = [...transactions].sort((a, b) => b.day - a.day);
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
