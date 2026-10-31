import { useCallback, useRef, useSyncExternalStore } from "react";

import type { TurnGroup } from "../contract/conversation/timeline-contract.ts";
import { CLOSED, type FindStore, type FindView } from "../find/find-types.ts";
import { groupAt, hitGroups } from "./timeline-groups.ts";

export type FindHits = { groups: ReadonlySet<number>; current: number | null; key: string };

type Cached = { view: FindView; groups: readonly TurnGroup[]; hits: FindHits };

const NO_HITS: FindHits = { groups: new Set(), current: null, key: "" };

const QUIET = (): (() => void) => () => {};

function hitsOf(view: FindView, groups: readonly TurnGroup[]): FindHits {
  if (!view.open || groups.length === 0) {
    return NO_HITS;
  }

  const hit = hitGroups(groups, view.list);
  const current = view.current === null ? null : groupAt(groups, view.current.ordinal);

  return { groups: hit, current, key: `${current}:${[...hit].join(",")}` };
}

/* B16 ticks; unchanged ticks never re-render the strip */
export function useFindHits(find: FindStore | null, groups: readonly TurnGroup[]): FindHits {
  const cached = useRef<Cached>({ view: CLOSED, groups, hits: NO_HITS });
  const snapshot = useCallback((): FindHits => {
    const view = find?.view() ?? CLOSED;
    const last = cached.current;

    if (last.view === view && last.groups === groups) {
      return last.hits;
    }

    const next = hitsOf(view, groups);
    const hits = next.key === last.hits.key ? last.hits : next;

    cached.current = { view, groups, hits };
    return hits;
  }, [find, groups]);

  return useSyncExternalStore(find?.subscribe ?? QUIET, snapshot);
}
