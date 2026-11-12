import { useCallback, useRef, useSyncExternalStore } from "react";

import type { MatchList } from "../find/find-matches.ts";
import type { TurnGroup } from "../contract/conversation/timeline-contract.ts";
import { CLOSED, type FindStore, type FindView } from "../find/find-types.ts";
import { groupAt, hitGroups } from "./timeline-groups.ts";

export type FindHits = { groups: ReadonlySet<number>; current: number | null; key: string };

type Cached = { view: FindView; groups: readonly TurnGroup[]; hits: FindHits };

/* stepping changes the view, not the list */
type Grouped = {
  list: MatchList;
  groups: readonly TurnGroup[];
  hit: ReadonlySet<number>;
  key: string;
};

const NO_HITS: FindHits = { groups: new Set(), current: null, key: "" };

const QUIET = (): (() => void) => () => {};

function groupedOf(last: Grouped | null, list: MatchList, groups: readonly TurnGroup[]): Grouped {
  if (last?.list === list && last.groups === groups) {
    return last;
  }

  const hit = hitGroups(groups, list);

  return { list, groups, hit, key: [...hit].join(",") };
}

function hitsOf(view: FindView, grouped: Grouped, groups: readonly TurnGroup[]): FindHits {
  const current = view.current === null ? null : groupAt(groups, view.current.ordinal);

  return { groups: grouped.hit, current, key: `${current}:${grouped.key}` };
}

/* B16 ticks; unchanged ticks never re-render the strip */
export function useFindHits(find: FindStore | null, groups: readonly TurnGroup[]): FindHits {
  const cached = useRef<Cached>({ view: CLOSED, groups, hits: NO_HITS });
  const grouped = useRef<Grouped | null>(null);
  const snapshot = useCallback((): FindHits => {
    const view = find?.view() ?? CLOSED;
    const last = cached.current;

    if (last.view === view && last.groups === groups) {
      return last.hits;
    }

    const idle = !view.open || groups.length === 0;

    /* closed find must not hold 50k-entry lists */
    grouped.current = idle ? null : groupedOf(grouped.current, view.list, groups);

    const next = idle || grouped.current === null ? NO_HITS : hitsOf(view, grouped.current, groups);
    const hits = next.key === last.hits.key ? last.hits : next;

    cached.current = { view, groups, hits };
    return hits;
  }, [find, groups]);

  return useSyncExternalStore(find?.subscribe ?? QUIET, snapshot);
}
