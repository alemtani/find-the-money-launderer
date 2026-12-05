import type { ClientId } from "../api/generated/ClientId";
import type { ClientView } from "../api/generated/ClientView";
import type { GameView } from "../api/generated/GameView";
import type { TxnView } from "../api/generated/TxnView";

/** The view's released transactions with either side in one of this client's accounts. */
export function clientTransactions(view: GameView, client: ClientView): TxnView[] {
  const accounts = new Set(client.accounts.map((a) => a.id));
  return view.transactions.filter((t) => accounts.has(t.from) || accounts.has(t.to));
}

/** A client's name from the view, by ID. */
export function clientName(view: GameView, id: ClientId): string {
  return view.clients.find((c) => c.id === id)?.name ?? id;
}
