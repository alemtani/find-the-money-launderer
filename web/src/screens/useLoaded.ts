import { useEffect, useState } from "react";

/** Loads once on mount. `set` replaces the value (with a newer view, say). */
export function useLoaded<T>(load: () => Promise<T>) {
  const [value, set] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    load().then(
      (v) => live && set(v),
      (e: unknown) => live && setError(e instanceof Error ? e.message : String(e)),
    );
    return () => {
      live = false;
    };
    // Loads on mount only; screens are keyed by what they load.
  }, []);
  return { value, error, set };
}
