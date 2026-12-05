import type { ClientView } from "../api/generated/ClientView";

/** Who the client is: kind and category, description, word on the street, accounts. */
export function ClientCard({ client }: { client: ClientView }) {
  const kind = client.kind === "business" ? "Business" : "Individual";
  return (
    <section aria-label="Client" className="client-card">
      <h3>{client.name}</h3>
      <p>{client.category === null ? kind : `${kind} · ${client.category}`}</p>
      <p>{client.description}</p>
      <p>
        <strong>Word on the street:</strong> {client.word_on_street}
      </p>
      <ul>
        {client.accounts.map((a) => (
          <li key={a.id}>
            {a.number} · {a.bank_name}
          </li>
        ))}
      </ul>
    </section>
  );
}
