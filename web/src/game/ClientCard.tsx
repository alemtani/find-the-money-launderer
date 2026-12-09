import type { ReactNode } from "react";
import type { ClientView } from "../api/generated/ClientView";

/** Who the client is: kind and category, description, word on the street. `actions` sit under
 * the card, beside the client they act on (C3's File SAR; M2's tools). */
export function ClientCard({
  client,
  cleared,
  actions,
}: {
  client: ClientView;
  cleared: boolean;
  actions?: ReactNode;
}) {
  const kind = client.kind === "business" ? "Business" : "Individual";
  return (
    <section aria-label="Client" className="client-card">
      <h3>{client.name}</h3>
      {cleared && <p className="cleared-mark">Cleared by your SAR</p>}
      <p className="kind">{client.category === null ? kind : `${kind} · ${client.category}`}</p>
      <p>{client.description}</p>
      <p>
        <strong>Word on the street:</strong> {client.word_on_street}
      </p>
      {actions}
    </section>
  );
}
