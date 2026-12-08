import { useRef, useState } from "react";
import { api } from "../api";
import { type Intent, NetworkFailure } from "../api/client";
import type { Action } from "../api/generated/Action";
import type { GameView } from "../api/generated/GameView";
import { type Redirect, redirectFor } from "../screens/redirect";
import { errorMessage } from "../screens/useLoaded";

export type ActionProblem =
  /** `422`: the rules refused it, for this reason. */
  | { kind: "refused"; reason: string }
  /** No response came back; `retry` resubmits the same intent. */
  | { kind: "network" }
  /** `412`: another tab moved the game on first. Redrawn as now; this action wasn't applied. */
  | { kind: "stale"; action: Action }
  /** Any other error response. Shown, not retried. */
  | { kind: "failed"; message: string };

/** One intent per tap. `applied` and `stale` both hand back a view to redraw from. A game that's
 * gone (`404`) goes to `onRedirect` instead of showing a problem. */
export function useAction(
  view: GameView,
  onView: (view: GameView) => void,
  onRedirect: (redirect: Redirect) => void,
) {
  const [pending, setPending] = useState(false);
  const [problem, setProblem] = useState<ActionProblem | null>(null);
  const inFlight = useRef(false);
  const lastIntent = useRef<Intent | null>(null);

  async function submit(intent: Intent) {
    // A second tap before the first answer is ignored, not a second intent.
    if (inFlight.current) return;
    inFlight.current = true;
    lastIntent.current = intent;
    setPending(true);
    setProblem(null);
    try {
      const result = await api.submit(intent);
      if (result.kind === "refused") setProblem({ kind: "refused", reason: result.reason });
      else {
        if (result.kind === "stale") setProblem({ kind: "stale", action: intent.action });
        onView(result.view);
      }
    } catch (e) {
      const redirect = redirectFor(e, intent.gameId);
      if (redirect !== null) return onRedirect(redirect);
      setProblem(
        e instanceof NetworkFailure
          ? { kind: "network" }
          : { kind: "failed", message: errorMessage(e) },
      );
    } finally {
      inFlight.current = false;
      setPending(false);
    }
  }

  return {
    pending,
    problem,
    run: (action: Action) => void submit(api.intend(view, action)),
    retry: () => {
      if (lastIntent.current !== null) void submit(lastIntent.current);
    },
  };
}
