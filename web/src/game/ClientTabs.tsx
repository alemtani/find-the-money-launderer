import type { ClientId } from "../api/generated/ClientId";
import type { ClientView } from "../api/generated/ClientView";

/** One tab per client, in the view's order. Switching tabs is display only: no request. */
export function ClientTabs({
  clients,
  open,
  onOpen,
}: {
  clients: ClientView[];
  open: ClientId;
  onOpen: (client: ClientId) => void;
}) {
  return (
    <div role="tablist" aria-label="Clients" className="tabs">
      {clients.map((c) => (
        <button
          key={c.id}
          role="tab"
          id={`tab-${c.id}`}
          aria-selected={c.id === open}
          aria-controls="client-panel"
          onClick={() => onOpen(c.id)}
        >
          {c.name}
        </button>
      ))}
    </div>
  );
}
