import type { GameView } from "../api/generated/GameView";
import type { SarView } from "../api/generated/SarView";

/** The SAR that ended the game, if one did. Not yet implemented. */
export function endingSar(_view: GameView): SarView | null {
  return null;
}
