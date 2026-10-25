import { createContext, useContext, useSyncExternalStore } from "react";

import type { FindStore } from "./find-types.ts";

export const FindContext = createContext<FindStore | null>(null);

const QUIET = (): (() => void) => () => {};

/* changes each time find steps onto this block */
export function useFindStepsOnto(ordinal: number): number {
  const find = useContext(FindContext);

  return useSyncExternalStore(find?.subscribe ?? QUIET, () => {
    const target = find?.target() ?? null;

    return target !== null && target.ordinal === ordinal ? target.token : 0;
  });
}
