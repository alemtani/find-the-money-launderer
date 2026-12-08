import { useState } from "react";

/** Give up: ends the game as a loss, after a confirm (DESIGN.md §3, functional 5). */
export function GiveUp({ onGiveUp, pending }: { onGiveUp: () => void; pending: boolean }) {
  const [confirming, setConfirming] = useState(false);
  if (!confirming) return <button onClick={() => setConfirming(true)}>Give up</button>;
  return (
    <span className="inline-row">
      <span>Give up this case? It ends as a loss.</span>
      <button onClick={onGiveUp} disabled={pending}>
        Confirm give up
      </button>
      <button onClick={() => setConfirming(false)} disabled={pending}>
        Cancel
      </button>
    </span>
  );
}
