import { useEffect, useState } from "react";

/** What a screen shows for a failed call. */
export function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Loads once on mount. `set` replaces the value (with a newer view, say). */
export function useLoaded<T>(load: () => Promise<T>) {
  const [value, set] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    load().then(
      (v) => live && set(v),
      (e: unknown) => live && setError(errorMessage(e)),
    );
    return () => {
      live = false;
    };
    // Loads on mount only; screens are keyed by what they load.
  }, []);
  return { value, error, set };
}
