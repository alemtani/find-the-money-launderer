import type { ClientView } from "../api/generated/ClientView";
import type { GameView } from "../api/generated/GameView";
import type { TxnView } from "../api/generated/TxnView";

/** The view's released transactions with either side in one of this client's accounts. */
export function clientTransactions(view: GameView, client: ClientView): TxnView[] {
  const accounts = new Set(client.accounts.map((a) => a.id));
  return view.transactions.filter((t) => accounts.has(t.from) || accounts.has(t.to));
}
