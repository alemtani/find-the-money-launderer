import { api } from "../api";
import type { GameId } from "../api/generated/GameId";
import type { Outcome } from "../api/generated/Outcome";
import { clientName } from "../game/clients";
import { LoadError } from "./LoadError";
import { useLoaded } from "./useLoaded";

const OUTCOMES: Record<Outcome, string> = {
  caught: "Caught",
  out_of_sars: "Out of SARs",
  money_gone: "The money's gone",
  gave_up: "Gave up",
};

/** M1's debrief, from the `DebriefStub`; the game's view gives the clients' names. */
export function DebriefScreen({ gameId }: { gameId: GameId }) {
  const loaded = useLoaded(() => Promise.all([api.getGame(gameId), api.getDebrief(gameId)]));
  if (loaded.error !== null) return <LoadError message={loaded.error} />;
  if (loaded.value === null) return <main>Loading…</main>;
  const [game, debrief] = loaded.value;
  return (
    <main>
      <p className="inline-row">
        <a href="#/">Your cases</a>
        <span>
          {game.case.title} · {game.case.bank_name}
        </span>
      </p>
      <h1>Debrief</h1>
      <h2>{debrief.verdict.text}</h2>
      {debrief.verdict.gloss !== null && <p>{debrief.verdict.gloss}</p>}
      <p>
        {OUTCOMES[debrief.outcome]} · ended on day {debrief.last_day}
      </p>
      <p>
        The launderer was <strong>{clientName(game, debrief.launderer)}</strong>.
      </p>
      <h3 id="your-sars">Your SARs</h3>
      {debrief.sars.length === 0 ? (
        <p>You filed no SARs.</p>
      ) : (
        <ol aria-labelledby="your-sars">
          {debrief.sars.map((s) => (
            <li key={s.index}>
              <p>
                Day {s.day} · {clientName(game, s.client)} ·{" "}
                {s.result === "launderer" ? "Right" : "Wrong"}
              </p>
              <p>{s.reason === null ? "No reason given." : `“${s.reason}”`}</p>
            </li>
          ))}
        </ol>
      )}
    </main>
  );
}
