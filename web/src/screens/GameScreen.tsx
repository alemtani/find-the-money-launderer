import { api } from "../api";
import type { ClientView } from "../api/generated/ClientView";
import type { GameId } from "../api/generated/GameId";
import type { GameView } from "../api/generated/GameView";
import { DayView, EndDayButton } from "../game/DayView";
import { GiveUp } from "../game/GiveUp";
import { SarForm } from "../game/SarForm";
import { Verdict } from "../game/Verdict";
import { staleNotice } from "../game/clients";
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
  const { status } = view;
  // The view is already the other tab's; the notice says this tab's action didn't count.
  const stale = action.problem?.kind === "stale" && (
    <p role="alert" className="banner warning">
      {staleNotice(view, action.problem.action)}
    </p>
  );
  if (status.state === "ended")
    return <Verdict view={view} verdict={status.verdict} notice={stale} />;
  const actions = (
    <>
      <div className="inline-row">
        <EndDayButton onEndDay={() => action.run({ type: "end_day" })} disabled={action.pending} />
        <GiveUp onGiveUp={() => action.run({ type: "give_up" })} pending={action.pending} />
      </div>
      {stale}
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
  );
  // Only the clients the view names as SAR candidates get the form: none on day 1, none cleared.
  const sarAction = (client: ClientView) =>
    status.sar_candidates.includes(client.id) && (
      <SarForm
        key={client.id}
        client={client}
        pending={action.pending}
        onFile={(reason) => action.run({ type: "file_sar", client: client.id, reason })}
      />
    );
  return <DayView view={view} actions={actions} sarAction={sarAction} />;
}
