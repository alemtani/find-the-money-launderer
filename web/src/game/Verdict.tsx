import type { ReactNode } from "react";
import type { GameView } from "../api/generated/GameView";
import { CaseLine } from "./CaseLine";
import type { VerdictLine } from "../api/generated/VerdictLine";
import { routeHash } from "../route";

/** The verdict screen of an ended game: its verdict line, then the way to the debrief. `notice`
 * says why this tab landed here, if its last action wasn't applied. */
export function Verdict({
  view,
  verdict,
  notice,
}: {
  view: GameView;
  verdict: VerdictLine;
  notice?: ReactNode;
}) {
  return (
    <main>
      <CaseLine header={view.case} />
      {notice}
      <h2>{verdict.text}</h2>
      {verdict.gloss !== null && <p>{verdict.gloss}</p>}
      <p>
        <a href={routeHash({ screen: "debrief", gameId: view.game_id })}>See the debrief</a>
      </p>
    </main>
  );
}
