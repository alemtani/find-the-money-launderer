import type { GameView } from "../api/generated/GameView";
import { clientName } from "./clients";

/** The morning banner: the result of the SAR filed at the end of yesterday, from the view. */
export function SarBanner({ view }: { view: GameView }) {
  const { banner } = view;
  if (banner === null) return null;
  const name = clientName(view, banner.client);
  return (
    <p role="status" className="banner">
      {banner.result === "innocent"
        ? `${name} isn't the launderer. They're cleared.`
        : `${name} is the launderer.`}
    </p>
  );
}
