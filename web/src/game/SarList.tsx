import type { DecoyView } from "../api/generated/DecoyView";
import type { GameView } from "../api/generated/GameView";
import type { SarView } from "../api/generated/SarView";
import { clientName } from "./clients";

/** "Your SARs": each SAR's day, client, result and reason, in order; the view gives the names. In
 * the debrief, `decoys` explains a wrong SAR on a decoy: why it looked suspicious, and why not. */
export function SarList({
  view,
  sars,
  decoys = [],
}: {
  view: GameView;
  sars: SarView[];
  decoys?: DecoyView[];
}) {
  return (
    <>
      <h3 id="your-sars">Your SARs</h3>
      {sars.length === 0 ? (
        <p>You filed no SARs.</p>
      ) : (
        <ol aria-labelledby="your-sars">
          {sars.map((s) => {
            const decoy =
              s.result === "innocent" ? decoys.find((d) => d.client === s.client) : undefined;
            return (
              <li key={s.index}>
                <p>
                  Day {s.day} · {clientName(view, s.client)} ·{" "}
                  {s.result === "launderer" ? "Right" : "Wrong"}
                </p>
                <p>{s.reason === null ? "No reason given." : `“${s.reason}”`}</p>
                {decoy !== undefined && (
                  <>
                    <p>Looked suspicious: {decoy.misconception}</p>
                    <p>Not a red flag here: {decoy.explanation}</p>
                  </>
                )}
              </li>
            );
          })}
        </ol>
      )}
    </>
  );
}
