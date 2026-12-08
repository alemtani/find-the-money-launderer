import { api } from "../api";
import { CaseLine } from "../game/CaseLine";
import type { GameId } from "../api/generated/GameId";
import type { Outcome } from "../api/generated/Outcome";
import { SarList } from "../game/SarList";
import { clientName } from "../game/clients";
import type { Go } from "../route";
import { LoadError } from "./LoadError";
import { useLoaded } from "./useLoaded";

const OUTCOMES: Record<Outcome, string> = {
  caught: "Caught",
  out_of_sars: "Out of SARs",
  money_gone: "The money's gone",
  gave_up: "Gave up",
};

/** M1's debrief, from the `DebriefStub`; the game's view gives the clients' names. */
export function DebriefScreen({ gameId, onOpen }: { gameId: GameId; onOpen: Go }) {
  const loaded = useLoaded(() => Promise.all([api.getGame(gameId), api.getDebrief(gameId)]));
  if (loaded.error !== null)
    return <LoadError cause={loaded.cause} gameId={gameId} onOpen={onOpen} />;
  if (loaded.value === null) return <main>Loading…</main>;
  const [game, debrief] = loaded.value;
  return (
    <main>
      <CaseLine header={game.case} />
      <h1>Debrief</h1>
      <h2>{debrief.verdict.text}</h2>
      {debrief.verdict.gloss !== null && <p>{debrief.verdict.gloss}</p>}
      <p>
        {OUTCOMES[debrief.outcome]} · ended on day {debrief.last_day}
      </p>
      <p>
        The launderer was <strong>{clientName(game, debrief.launderer)}</strong>.
      </p>
      <SarList view={game} sars={debrief.sars} />
    </main>
  );
}
