import type { ApiResult } from "../api/markhor-api.ts";
import type { ProjectSearchResults } from "../contract/workspace/project-search-contract.ts";
import type { ProjectSearchApi } from "./project-search-api.ts";
import {
  EMPTY_INPUT,
  isSearchable,
  parseInput,
  queryProblem,
  searchKey,
  settleMs,
  type ParsedQuery,
  type SearchInput,
} from "./project-search-queries.ts";

const SLOW_MS = 300;

export type SearchStatus =
  | { kind: "idle" }
  | { kind: "problem"; message: string }
  | { kind: "waiting" }
  | { kind: "searching"; slow: boolean }
  | { kind: "ready" }
  | { kind: "rejected"; message: string }
  | { kind: "offline"; message: string };

/* results: the last answer, kept while the next search runs */
export type SearchView = {
  input: SearchInput;
  status: SearchStatus;
  results: ProjectSearchResults | null;
};

export type SearchSource = {
  api: Pick<ProjectSearchApi, "searchProject">;
  onUnauthorized(): void;
  settleMs?: (text: string) => number;
  slowMs?: number;
};

export type SavedSearch = { input: SearchInput; results: ProjectSearchResults | null };

export type ProjectSearchStore = {
  view(): SearchView;
  subscribe(listener: () => void): () => void;
  setInput(input: SearchInput): void;
  /* sends a restored query; safe to call again after stop */
  start(): void;
  /* sends the same query again, after an offline answer */
  retry(): void;
  /* aborts what is in flight; the view stays */
  stop(): void;
};

function failure(
  result: Exclude<ApiResult<unknown>, { kind: "ok" }>,
  source: SearchSource,
): SearchStatus {
  if (result.kind === "unknown") {
    return { kind: "offline", message: "Not connected. These are the last results." };
  }

  if (result.status === 401) {
    source.onUnauthorized();
  }

  const refused = result.status < 500 && result.status !== 429;
  const message = result.error.message;

  return refused ? { kind: "rejected", message } : { kind: "offline", message };
}

export function createProjectSearchStore(
  source: SearchSource,
  conversationId: string,
  saved?: SavedSearch,
): ProjectSearchStore {
  const listeners = new Set<() => void>();
  let view: SearchView = {
    input: saved?.input ?? EMPTY_INPUT,
    status: { kind: "idle" },
    results: saved?.results ?? null,
  };
  let controller: AbortController | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let slowTimer: ReturnType<typeof setTimeout> | undefined;
  /* the key waiting to be sent or in flight */
  let pendingKey: string | null = null;
  /* the last answer or refusal, kept so typing back restores it */
  let settled: { key: string; status: SearchStatus } | null = null;

  function publish(next: Partial<SearchView>): void {
    view = { ...view, ...next };
    listeners.forEach((listener) => listener());
  }

  function cancel(): void {
    clearTimeout(timer);
    clearTimeout(slowTimer);
    controller?.abort();
    controller = null;
    pendingKey = null;
  }

  async function send(query: ParsedQuery, key: string): Promise<void> {
    const active = new AbortController();

    cancel();
    controller = active;
    pendingKey = key;
    publish({ status: { kind: "searching", slow: false } });
    slowTimer = setTimeout(() => {
      if (controller === active) {
        publish({ status: { kind: "searching", slow: true } });
      }
    }, source.slowMs ?? SLOW_MS);

    const result = await source.api.searchProject(conversationId, query, active.signal);

    if (controller !== active || active.signal.aborted) {
      return;
    }

    clearTimeout(slowTimer);
    controller = null;
    pendingKey = null;

    const status: SearchStatus = result.kind === "ok" ? { kind: "ready" } : failure(result, source);

    settled = { key, status };
    publish(result.kind === "ok" ? { status, results: result.value } : { status });
  }

  function setInput(input: SearchInput): void {
    const query = parseInput(input);
    const problem = queryProblem(query);

    publish({ input });

    if (problem !== null || !isSearchable(query)) {
      cancel();
      settled = null;
      publish(
        problem === null
          ? { status: { kind: "idle" }, results: null }
          : { status: { kind: "problem", message: problem } },
      );
      return;
    }

    const key = searchKey(query);

    if (key === pendingKey) {
      return;
    }

    cancel();

    if (settled?.key === key) {
      publish({ status: settled.status });
      return;
    }

    pendingKey = key;
    publish({ status: { kind: "waiting" } });
    timer = setTimeout(() => void send(query, key), (source.settleMs ?? settleMs)(query.text));
  }

  return {
    view: () => view,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    setInput,
    start() {
      const query = parseInput(view.input);
      const key = searchKey(query);

      if (isSearchable(query) && pendingKey === null && settled?.key !== key) {
        void send(query, key);
      }
    },
    retry() {
      const query = parseInput(view.input);

      if (isSearchable(query)) {
        void send(query, searchKey(query));
      }
    },
    stop: cancel,
  };
}
