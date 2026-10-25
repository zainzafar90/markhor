import { useMemo, useSyncExternalStore } from "react";

import type { TurnGroup } from "../contract/timeline-contract.ts";
import { CLOSED, type FindStore } from "../find/find-types.ts";
import { groupAt, hitGroups } from "./timeline-groups.ts";

export type FindHits = { groups: ReadonlySet<number>; current: number | null };

const NO_HITS: FindHits = { groups: new Set(), current: null };

const QUIET = (): (() => void) => () => {};
const CLOSED_VIEW = (): typeof CLOSED => CLOSED;

/* B16: groups holding find matches, and the current one */
export function useFindHits(find: FindStore | null, groups: readonly TurnGroup[]): FindHits {
  const view = useSyncExternalStore(find?.subscribe ?? QUIET, find?.view ?? CLOSED_VIEW);
  const { open, list, current } = view;

  return useMemo(() => {
    if (!open || groups.length === 0) {
      return NO_HITS;
    }

    return {
      groups: hitGroups(groups, list),
      current: current === null ? null : groupAt(groups, current.ordinal),
    };
  }, [open, list, current, groups]);
}
