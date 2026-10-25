import type { BlockIndex } from "../transcript/transcript-blocks.ts";
import {
  countsLocally,
  fetchMatches,
  NO_SERVER,
  serverOf,
  statusOf,
  type FindSource,
  type ServerMatches,
} from "./find-fetch.ts";
import { localCounts, sameCounts } from "./find-local.ts";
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

type Server = ServerMatches;

const NO_VIEWPORT = (): ViewportStart | null => null;

export function createFindStore(
  conversationId: string,
  blocks: BlockIndex,
  options: FindOptions,
): FindStore {
  const listeners = new Set<() => void>();
  let view: FindView = CLOSED;
  let server: Server = NO_SERVER;
  let local = new Map<number, number>();
  let pattern: RegExp | null = null;
  let target: FindTarget | null = null;
  let token = 0;
  let request = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let recountQueued = false;
  let stopBlocks: (() => void) | null = null;
  let viewportStart = NO_VIEWPORT;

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
      publish({ list: merged() });
    }
  }

  /* a fresh result starts at the viewport, unshown */
  function settle(next: Server, status: FindStatus): void {
    server = next;
    local = countsLocally(status) ? localCounts(blocks, pattern, next.floor) : new Map();

    const list = merged();
    const current = refAt(list, firstFrom(list, viewportStart()) ?? -1);

    publish({ list, status, truncated: next.truncated, current, shown: false });
  }

  async function search(text: string): Promise<void> {
    request += 1;

    const mine = request;
    const outcome = await fetchMatches(options, conversationId, text);

    if (mine === request && view.open) {
      settle(serverOf(outcome), statusOf(outcome));
    }
  }

  function setQuery(raw: string): void {
    const { query, cut } = clipQuery(raw);

    clearTimeout(timer);
    request += 1;
    pattern = phrasePattern(findWords(query));
    server = NO_SERVER;
    local = new Map();

    if (pattern === null) {
      publish({ ...CLOSED, open: true, query, cut });
      return;
    }

    publish({ query, cut, status: { kind: "searching" } });
    timer = setTimeout(() => void search(query.trim()), settleMs(query, options.debounceMs));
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

      stopBlocks = blocks.subscribeAny(() => {
        if (!recountQueued) {
          recountQueued = true;
          queueMicrotask(recount);
        }
      });
      publish({ ...CLOSED, open: true });
    },
    close() {
      clearTimeout(timer);
      stopBlocks?.();
      stopBlocks = null;
      request += 1;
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
      clearTimeout(timer);
      stopBlocks?.();
      stopBlocks = null;
      request += 1;
      view = CLOSED;
      listeners.clear();
    },
  };
}
