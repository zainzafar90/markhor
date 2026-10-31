import { createWatchedWorker } from "../workers/watched-worker-link.ts";
import type { Span } from "./project-search-highlight.ts";
import type { ParsedQuery } from "./project-search-queries.ts";

export type HighlightRequest = { id: number; text: string; query: ParsedQuery };

export type HighlightResponse = { id: number; spans: Span[] };

export type HighlightHandlers = {
  onResponse(response: HighlightResponse): void;
  onCrash(): void;
};

export type HighlightLink = { send(request: HighlightRequest): void; terminate(): void };

export type HighlightClient = {
  /* null: no marks; the pattern hung, or no worker */
  spans(text: string, query: ParsedQuery): Promise<Span[] | null>;
};

type Waiting = {
  key: string;
  text: string;
  query: ParsedQuery;
  settle(spans: Span[] | null): void;
};

function keyOf(query: ParsedQuery): string {
  return JSON.stringify([query.regex, query.caseSensitive, query.wholeWord, query.text]);
}

/* a user regex can backtrack forever; only a worker can be stopped */
export function createHighlightClient(options: {
  spawn(handlers: HighlightHandlers): HighlightLink;
  timeoutMs: number;
}): HighlightClient {
  const hung = new Set<string>();
  const worker = createWatchedWorker<HighlightRequest, HighlightResponse, Waiting>({
    spawn: (handlers) =>
      options.spawn({
        onResponse: handlers.onResponse,
        onCrash: () => handlers.onCrash("search highlight worker crashed"),
      }),
    timeoutMs: options.timeoutMs,
    stallReason: "search highlighting stopped answering",
    onAnswer: (entry, response) => entry.settle(response.spans),
    onLost(lost, _reason, cause) {
      if (cause === "crashed") {
        lost.forEach(({ entry }) => entry.settle(null));
        return;
      }

      /* queued requests did nothing wrong; they restart on a new worker */
      const [running, ...queued] = lost;

      if (running !== undefined) {
        hung.add(running.entry.key);
        running.entry.settle(null);
      }

      queued.forEach(({ entry }) => (hung.has(entry.key) ? entry.settle(null) : submit(entry)));
    },
  });

  function submit(entry: Waiting): void {
    try {
      worker.submit(entry, (id) => ({ id, text: entry.text, query: entry.query }));
    } catch (error) {
      console.warn("markhor: search highlighting could not start", error);
      entry.settle(null);
    }
  }

  return {
    spans(text, query) {
      const key = keyOf(query);

      if (hung.has(key)) {
        return Promise.resolve(null);
      }

      return new Promise((resolve) => submit({ key, text, query, settle: resolve }));
    },
  };
}
