import { useState } from "react";
import { api } from "../api";
import type { CaseListItem } from "../api/generated/CaseListItem";
import type { Route } from "../route";
import { useLoaded } from "./useLoaded";

export function CaseList({ onOpen }: { onOpen: (route: Route) => void }) {
  const cases = useLoaded(() => api.listCases().then((list) => list.cases));
  return (
    <main>
      <h1>Your cases</h1>
      {cases.error !== null && <p role="alert">Couldn't load your cases: {cases.error}</p>}
      {cases.value === null && cases.error === null && <p>Loading…</p>}
      {cases.value !== null && (
        <ul>
          {cases.value.map((c) => (
            <CaseLine key={c.scenario_id} item={c} onOpen={onOpen} />
          ))}
        </ul>
      )}
    </main>
  );
}

function CaseLine({ item, onOpen }: { item: CaseListItem; onOpen: (route: Route) => void }) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function start() {
    setBusy(true);
    setError(null);
    try {
      const result = await api.startGame(item.scenario_id);
      // A 409 means a game already exists: open it rather than the briefing.
      onOpen(
        result.kind === "started"
          ? { screen: "briefing", gameId: result.gameId }
          : { screen: "game", gameId: result.gameId },
      );
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      setBusy(false);
    }
  }

  const gameId = item.game_id;
  return (
    <li className="case-line">
      <span>
        {item.title} · {item.bank_name}, {item.country}
      </span>
      {gameId === null ? (
        <button onClick={start} disabled={busy}>
          Start
        </button>
      ) : (
        <button onClick={() => onOpen({ screen: "game", gameId })}>Resume</button>
      )}
      {error !== null && <span role="alert">Couldn't start: {error}</span>}
    </li>
  );
}
