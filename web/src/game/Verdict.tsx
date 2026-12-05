import type { GameView } from "../api/generated/GameView";
import type { VerdictLine } from "../api/generated/VerdictLine";
import { routeHash } from "../route";

/** The verdict screen of an ended game: its verdict line, then the way to the debrief. */
export function Verdict({ view, verdict }: { view: GameView; verdict: VerdictLine }) {
  return (
    <main>
      <p className="inline-row">
        <a href="#/">Your cases</a>
        <span>
          {view.case.title} · {view.case.bank_name}
        </span>
      </p>
      <h2>{verdict.text}</h2>
      {verdict.gloss !== null && <p>{verdict.gloss}</p>}
      <p>
        <a href={routeHash({ screen: "debrief", gameId: view.game_id })}>See the debrief</a>
      </p>
    </main>
  );
}
