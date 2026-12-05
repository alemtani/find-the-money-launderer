import { useEffect, useState } from "react";
import { api } from "./api";
import type { CaseListItem } from "./api/generated/CaseListItem";

// Only what C1's smoke test needs: the case list, loaded through the API client. C2 builds the
// screens.
export function App() {
  const [cases, setCases] = useState<CaseListItem[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.listCases().then(
      (list) => setCases(list.cases),
      (e: unknown) => setError(String(e)),
    );
  }, []);

  return (
    <main style={{ fontFamily: "system-ui, sans-serif", padding: "0 16px" }}>
      <h1>Your cases</h1>
      {error !== null && <p role="alert">Couldn't load your cases: {error}</p>}
      {cases === null && error === null && <p>Loading…</p>}
      {cases !== null && (
        <ul>
          {cases.map((c) => (
            <li key={c.scenario_id}>
              {c.title} · {c.bank_name}, {c.country}
            </li>
          ))}
        </ul>
      )}
    </main>
  );
}
