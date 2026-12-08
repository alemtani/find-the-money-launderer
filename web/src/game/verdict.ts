import type { GameView } from "../api/generated/GameView";
import type { SarView } from "../api/generated/SarView";

/** The SAR that ended the game, if one did: the last SAR, filed on the game's last day. Its
 * result would have come the next morning, so the verdict screen is the only place it shows. */
export function endingSar(view: GameView): SarView | null {
  if (view.status.state !== "ended") return null;
  const last = view.sars.at(-1);
  return last !== undefined && last.day === view.status.last_day ? last : null;
}
