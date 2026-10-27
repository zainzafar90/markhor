import type { BlockIndex } from "../transcript/transcript-blocks.ts";
import {
  countsLocally,
  NO_SERVER,
  serverOf,
  statusOf,
  type FindSource,
  type ServerMatches,
} from "./find-fetch.ts";
import { loadedTotal, localCounts, sameCounts } from "./find-local.ts";
import { recountSelection } from "./find-selection.ts";
import { createFindRequest } from "./find-request.ts";
import { clipQuery, findWords, phrasePattern, settleMs } from "./find-match.ts";
import {
  firstFrom,
  indexOf,
  refAt,
  stepIndex,
  withLocal,
  withoutBlock,
  type MatchList,
  type ViewportStart,
} from "./find-matches.ts";
import {
  CLOSED,
  type FindStatus,
  type FindStore,
  type FindTarget,
  type FindView,
} from "./find-types.ts";

export type FindOptions = FindSource & { debounceMs: number };

export function createFindStore(
  conversationId: string,
  blocks: BlockIndex,
  options: FindOptions,
): FindStore {
  const listeners = new Set<() => void>();
  let view: FindView = CLOSED;
  let server: ServerMatches = NO_SERVER;
  let local = new Map<number, number>();
  let pattern: RegExp | null = null;
  let target: FindTarget | null = null;
  let token = 0;
  let recountQueued = false;
  let stopBlocks: (() => void) | null = null;
  let viewportStart = (): ViewportStart | null => null;
  const requests = createFindRequest(options, conversationId, (outcome) => {
    settle(serverOf(outcome), statusOf(outcome));
  });

  function publish(next: Partial<FindView>): void {
    const list = next.list ?? view.list;
    const current = next.current === undefined ? view.current : next.current;

    view = { ...view, ...next, index: current === null ? null : indexOf(list, current) };
    listeners.forEach((listener) => listener());
  }

  function merged(): MatchList {
    return withLocal(server.list, server.floor, local);
  }

  function recount(): void {
    recountQueued = false;

    if (pattern === null || !countsLocally(view.status)) {
      return;
    }

    const counts = localCounts(blocks, pattern, server.floor);

    if (!sameCounts(counts, local)) {
      local = counts;

      const next = recountSelection(view, merged(), viewportStart());

      target = next.shown ? target : null;
      publish(next);
    }
  }

  /* a fresh result starts at the viewport, unshown */
  function settle(next: ServerMatches, status: FindStatus): void {
    server = next;
    local = countsLocally(status) ? localCounts(blocks, pattern, next.floor) : new Map();

    const list = merged();
    const current = refAt(list, firstFrom(list, viewportStart()) ?? -1);

    publish({ list, status, truncated: next.truncated, current, shown: false });
  }

  function setQuery(raw: string): void {
    const { query, cut } = clipQuery(raw);

    requests.cancel();
    target = null;
    pattern = phrasePattern(findWords(query));
    server = NO_SERVER;
    local = new Map();

    if (pattern === null) {
      publish({ ...CLOSED, open: true, query, cut });
      return;
    }

    publish({ query, cut, status: { kind: "searching", loaded: 0 } });
    requests.start(query.trim(), settleMs(query, options.debounceMs), () => {
      publish({ status: { kind: "searching", loaded: loadedTotal(blocks, pattern) } });
    });
  }

  function reveal(index: number): void {
    const ref = refAt(view.list, index);

    if (ref === null) {
      return;
    }

    token += 1;
    target = { ...ref, token };
    publish({ current: ref, shown: true });
  }

  return {
    view: () => view,
    target: () => target,
    pattern: () => pattern,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    open() {
      if (view.open) {
        return;
      }

      const stops = [
        blocks.subscribeAny(() => {
          if (!recountQueued) {
            recountQueued = true;
            queueMicrotask(recount);
          }
        }),
        blocks.subscribeRewound(() => {
          if (pattern !== null) {
            requests.start(view.query.trim(), 0);
          }
        }),
      ];

      stopBlocks = () => stops.forEach((stop) => stop());
      publish({ ...CLOSED, open: true });
    },
    close() {
      requests.cancel();
      stopBlocks?.();
      stopBlocks = null;
      pattern = null;
      target = null;
      server = NO_SERVER;
      local = new Map();
      publish(CLOSED);
    },
    setQuery,
    step(delta) {
      const { index, list, shown } = view;

      if (index === null || list.total === 0) {
        return;
      }

      reveal(shown || delta === -1 ? stepIndex(index, list.total, delta) : index);
    },
    drop(ordinal) {
      target = null;
      server = { ...server, list: withoutBlock(server.list, ordinal) };
      local.delete(ordinal);

      const list = merged();
      const index = Math.min(view.index ?? 0, list.total - 1);

      publish({ list, current: refAt(list, index) });
      reveal(index);
    },
    setViewportStart(read) {
      viewportStart = read;
    },
    dispose() {
      requests.cancel();
      target = null;
      stopBlocks?.();
      stopBlocks = null;
      view = CLOSED;
      listeners.clear();
    },
  };
}
