import type { CaseHeader } from "../api/generated/CaseHeader";

/** The way back to the case list, which case this is, and help. Heads every game screen. */
export function CaseLine({ header }: { header: CaseHeader }) {
  return (
    <p className="inline-row">
      <a href="#/">Your cases</a>
      <span>
        {header.title} · {header.bank_name}
      </span>
      <a href="#/help">Help</a>
    </p>
  );
}
