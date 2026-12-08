import { useState } from "react";
import { api } from "../api";
import type { CaseListItem } from "../api/generated/CaseListItem";
import type { GameId } from "../api/generated/GameId";
import type { Route } from "../route";
import { errorMessage, useLoaded } from "./useLoaded";

export function CaseList({ onOpen }: { onOpen: (route: Route) => void }) {
  const list = useLoaded(() => api.listCases());
  // After a discard, the list is read again: the case is back to not started.
  const reload = () => api.listCases().then(list.set);
  const onDiscarded = list.value?.dev_mode === true ? reload : null;
  return (
    <main>
      <h1>Your cases</h1>
      {list.error !== null && <p role="alert">Couldn't load your cases: {list.error}</p>}
      {list.value === null && list.error === null && <p>Loading…</p>}
      {list.value !== null && (
        <ul>
          {list.value.cases.map((c) => (
            <CaseLine
              key={c.scenario_id}
              item={c}
              onOpen={onOpen}
              onDiscarded={onDiscarded}
            />
          ))}
        </ul>
      )}
    </main>
  );
}

/** `onDiscarded` is set only in dev mode, where the dev reset exists. */
function CaseLine({
  item,
  onOpen,
  onDiscarded,
}: {
  item: CaseListItem;
  onOpen: (route: Route) => void;
  onDiscarded: (() => Promise<void>) | null;
}) {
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
      setError(errorMessage(e));
      setBusy(false);
    }
  }

  const gameId = item.game_id;
  return (
    <li className="inline-row">
      <span>
        {item.title} · {item.bank_name}, {item.country}
      </span>
      {gameId === null ? (
        <button onClick={start} disabled={busy}>
          Start
        </button>
      ) : item.status === "ended" ? (
        <button onClick={() => onOpen({ screen: "debrief", gameId })}>See debrief</button>
      ) : (
        <button onClick={() => onOpen({ screen: "game", gameId })}>Resume</button>
      )}
      {gameId !== null && onDiscarded !== null && (
        <DiscardGame gameId={gameId} onDiscarded={onDiscarded} />
      )}
      {error !== null && <span role="alert">Couldn't start: {error}</span>}
    </li>
  );
}

/** The dev reset (dev mode only): discard the game, after a confirm, so the case starts again. */
function DiscardGame({
  gameId,
  onDiscarded,
}: {
  gameId: GameId;
  onDiscarded: () => Promise<void>;
}) {
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function discard() {
    setBusy(true);
    setError(null);
    try {
      await api.discardGame(gameId);
      await onDiscarded();
    } catch (e) {
      setError(errorMessage(e));
      setBusy(false);
    }
  }

  if (!confirming) return <button onClick={() => setConfirming(true)}>Discard game</button>;
  return (
    <span className="inline-row">
      <span>Discard this game? It can't be undone.</span>
      <button onClick={discard} disabled={busy}>
        Confirm discard
      </button>
      <button onClick={() => setConfirming(false)} disabled={busy}>
        Cancel
      </button>
      {error !== null && <span role="alert">Couldn't discard: {error}</span>}
    </span>
  );
}
