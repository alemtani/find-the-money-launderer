import { api } from "../api";
import type { GameId } from "../api/generated/GameId";
import type { Route } from "../route";
import { useLoaded } from "./useLoaded";

export function Briefing({ gameId, onOpen }: { gameId: GameId; onOpen: (route: Route) => void }) {
  const game = useLoaded(() => api.getGame(gameId));
  if (game.error !== null) return <LoadError message={game.error} />;
  if (game.value === null) return <main>Loading…</main>;
  const { title, bank_name, country, briefing } = game.value.case;
  return (
    <main>
      <h1>{title}</h1>
      <p>
        {bank_name}, {country}
      </p>
      <p>{briefing}</p>
      <button onClick={() => onOpen({ screen: "game", gameId })}>Start day 1</button>
    </main>
  );
}

export function LoadError({ message }: { message: string }) {
  return (
    <main>
      <p role="alert">Couldn't load this game: {message}</p>
      <a href="#/">Your cases</a>
    </main>
  );
}
