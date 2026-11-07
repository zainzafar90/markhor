import { createContext, useContext, useSyncExternalStore } from "react";

import type { FindStore } from "./find-types.ts";

export const FindContext = createContext<FindStore | null>(null);

const QUIET = (): (() => void) => () => {};

/* the live pattern; null while find is closed */
export function useFindPattern(): RegExp | null {
  const find = useContext(FindContext);

  return useSyncExternalStore(find?.subscribe ?? QUIET, () => find?.pattern() ?? null);
}

/* changes each time find steps onto this block */
export function useFindStepsOnto(ordinal: number): number {
  const find = useContext(FindContext);

  return useSyncExternalStore(find?.subscribe ?? QUIET, () => {
    const target = find?.target() ?? null;

    return target !== null && target.ordinal === ordinal ? target.token : 0;
  });
}
