import { api } from "../api";
import type { GameId } from "../api/generated/GameId";
import type { Go } from "../route";
import { LoadError } from "./LoadError";
import { useLoaded } from "./useLoaded";

export function Briefing({ gameId, onOpen }: { gameId: GameId; onOpen: Go }) {
  const game = useLoaded(() => api.getGame(gameId));
  if (game.error !== null) return <LoadError cause={game.cause} gameId={gameId} onOpen={onOpen} />;
  if (game.value === null) return <main>Loading…</main>;
  const { title, bank_name, country, briefing } = game.value.case;
  return (
    <main>
      <h1>{title}</h1>
      <p>
        Your bank: {bank_name} ({country})
      </p>
      <p>{briefing}</p>
      {/* Replaces the briefing in history, so Back from the day goes to the case list. */}
      <button onClick={() => onOpen({ screen: "game", gameId }, { replace: true })}>
        Start day 1
      </button>
    </main>
  );
}
