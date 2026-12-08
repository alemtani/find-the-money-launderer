import { useEffect, useState } from "react";

/** What a screen shows for a failed call. */
export function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Loads once on mount. `set` replaces the value (with a newer view, say). `cause` is the
 * failure itself, for a screen that acts on what it was. */
export function useLoaded<T>(load: () => Promise<T>) {
  const [value, set] = useState<T | null>(null);
  const [failure, setFailure] = useState<{ cause: unknown } | null>(null);
  useEffect(() => {
    let live = true;
    load().then(
      (v) => live && set(v),
      (cause: unknown) => live && setFailure({ cause }),
    );
    return () => {
      live = false;
    };
    // Loads on mount only; screens are keyed by what they load.
  }, []);
  const error = failure === null ? null : errorMessage(failure.cause);
  return { value, error, cause: failure?.cause, set };
}
