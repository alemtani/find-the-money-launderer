import { api } from "../api";
import type { GameId } from "../api/generated/GameId";
import type { GameView } from "../api/generated/GameView";
import { DayView, EndDayButton } from "../game/DayView";
import { useAction } from "../game/useAction";
import { LoadError } from "./LoadError";
import { useLoaded } from "./useLoaded";

/** Loads the game from the server (this is also the resume), then shows its latest view. */
export function GameScreen({ gameId }: { gameId: GameId }) {
  const game = useLoaded(() => api.getGame(gameId));
  if (game.error !== null) return <LoadError message={game.error} />;
  if (game.value === null) return <main>Loading…</main>;
  return <Playing view={game.value} onView={game.set} />;
}

function Playing({ view, onView }: { view: GameView; onView: (view: GameView) => void }) {
  const action = useAction(view, onView);
  const actions =
    view.status.state === "playing" ? (
      <>
        <EndDayButton onEndDay={() => action.run({ type: "end_day" })} disabled={action.pending} />
        {action.problem?.kind === "refused" && <p role="alert">{action.problem.reason}</p>}
        {action.problem?.kind === "failed" && (
          <p role="alert">Something went wrong: {action.problem.message}</p>
        )}
        {action.problem?.kind === "network" && (
          <p role="alert">
            No connection.{" "}
            <button onClick={action.retry} disabled={action.pending}>
              Try again
            </button>
          </p>
        )}
      </>
    ) : null;
  return <DayView view={view} actions={actions} />;
}
