import { useContext, useSyncExternalStore } from "react";

import { FindContext } from "../../find/find-context.ts";
import { countMatches } from "../../find/find-match.ts";

const QUIET = (): (() => void) => () => {};

export function richSourceMatches(source: string, pattern: RegExp | null, open: boolean): boolean {
  return open && countMatches(source, pattern) > 0;
}

export function useRichSourceMatch(source: string): boolean {
  const find = useContext(FindContext);

  return useSyncExternalStore(find?.subscribe ?? QUIET, () =>
    richSourceMatches(source, find?.pattern() ?? null, find?.view().open ?? false),
  );
}
