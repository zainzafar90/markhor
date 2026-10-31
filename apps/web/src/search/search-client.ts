import type { SearchHit } from "../contract/conversation/search-contract.ts";
import { describeFailure, type MarkhorApi } from "../api/markhor-api.ts";

export type SearchState =
  | { kind: "idle" }
  | { kind: "loading"; query: string }
  | { kind: "results"; query: string; hits: readonly SearchHit[] }
  | { kind: "invalid"; query: string; message: string }
  | { kind: "failed"; query: string; message: string };

export type SearchTimers = {
  setTimeout(run: () => void, ms: number): unknown;
  clearTimeout(handle: unknown): void;
};

export type SearchClientOptions = {
  search: MarkhorApi["search"];
  timers: SearchTimers;
  onUnauthorized(): void;
  delayMs?: number;
};

export type SearchClient = {
  state(): SearchState;
  subscribe(listener: () => void): () => void;
  update(text: string): void;
  retry(): void;
  dispose(): void;
};

export const SEARCH_DEBOUNCE_MS = 200;

/* debounced; only the newest request may land */
export function createSearchClient(options: SearchClientOptions): SearchClient {
  const listeners = new Set<() => void>();
  let state: SearchState = { kind: "idle" };
  let timer: unknown = null;
  let ticket = 0;

  function set(next: SearchState): void {
    state = next;
    listeners.forEach((listener) => listener());
  }

  function cancelPending(): void {
    ticket += 1;

    if (timer !== null) {
      options.timers.clearTimeout(timer);
      timer = null;
    }
  }

  async function run(query: string): Promise<void> {
    timer = null;

    const mine = ticket;
    const result = await options.search(query);

    if (mine !== ticket) {
      return;
    }

    if (result.kind === "ok") {
      set({ kind: "results", query, hits: result.value.hits });
      return;
    }

    if (result.kind === "rejected" && result.status === 401) {
      options.onUnauthorized();
    }

    if (result.kind === "rejected" && result.status === 400) {
      set({ kind: "invalid", query, message: result.error.message });
      return;
    }

    set({ kind: "failed", query, message: describeFailure(result) });
  }

  function isCurrent(query: string): boolean {
    return state.kind !== "idle" && state.kind !== "failed" && state.query === query;
  }

  function update(text: string): void {
    const query = text.trim();

    if (isCurrent(query)) {
      return;
    }

    cancelPending();

    if (query === "") {
      set({ kind: "idle" });
      return;
    }

    set({ kind: "loading", query });
    timer = options.timers.setTimeout(() => void run(query), options.delayMs ?? SEARCH_DEBOUNCE_MS);
  }

  return {
    state: () => state,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    update,
    retry: () => {
      if (state.kind !== "idle") {
        update(state.query);
      }
    },
    dispose: cancelPending,
  };
}
