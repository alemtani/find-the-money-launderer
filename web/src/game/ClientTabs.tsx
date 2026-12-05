import type { ClientId } from "../api/generated/ClientId";
import type { ClientView } from "../api/generated/ClientView";

/** One tab per client, in the view's order, cleared clients marked. Switching tabs is display
 * only: no request. */
export function ClientTabs({
  clients,
  cleared,
  open,
  onOpen,
}: {
  clients: ClientView[];
  cleared: ClientId[];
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
          className={cleared.includes(c.id) ? "cleared" : undefined}
          onClick={() => onOpen(c.id)}
        >
          {c.name}
          {cleared.includes(c.id) && <span className="cleared-mark"> · Cleared</span>}
        </button>
      ))}
    </div>
  );
}
