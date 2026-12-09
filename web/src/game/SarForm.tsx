import { useState } from "react";
import type { ClientView } from "../api/generated/ClientView";

/** The longest reason the server takes (DESIGN.md §4). `maxLength` counts UTF-16 units, at
 * least one per character, so the box can't send more than the server's 500 characters. */
const REASON_MAX = 500;

/** File SAR on one client: an optional reason, then Confirm. A blank reason is sent as none. */
export function SarForm({
  client,
  onFile,
  pending,
}: {
  client: ClientView;
  onFile: (reason: string | null) => void;
  pending: boolean;
}) {
  const [open, setOpen] = useState(false);
  const [reason, setReason] = useState("");
  if (!open) return <button onClick={() => setOpen(true)}>File SAR on {client.name}</button>;
  return (
    <form
      className="sar-form"
      onSubmit={(e) => {
        e.preventDefault();
        onFile(reason.trim() === "" ? null : reason);
      }}
    >
      <label htmlFor="sar-reason">Why (optional)</label>
      <textarea
        id="sar-reason"
        rows={3}
        maxLength={REASON_MAX}
        value={reason}
        onChange={(e) => setReason(e.target.value)}
      />
      <span className="counter">
        {reason.length}/{REASON_MAX}
      </span>
      <div className="inline-row">
        <button type="submit" disabled={pending}>
          Confirm SAR
        </button>
        <button
          type="button"
          className="secondary"
          onClick={() => {
            setOpen(false);
            setReason("");
          }}
        >
          Cancel
        </button>
      </div>
    </form>
  );
}
