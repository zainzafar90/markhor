import type { Span } from "./project-search-highlight.ts";
import type { ParsedQuery } from "./project-search-query.ts";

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

type Waiting = { key: string; settle(spans: Span[] | null): void };

function keyOf(query: ParsedQuery): string {
  return JSON.stringify([query.regex, query.caseSensitive, query.wholeWord, query.text]);
}

/* a user regex can backtrack forever; only a worker can be stopped */
export function createHighlightClient(options: {
  spawn(handlers: HighlightHandlers): HighlightLink;
  timeoutMs: number;
}): HighlightClient {
  const waiting = new Map<number, Waiting>();
  const hung = new Set<string>();
  let link: HighlightLink | null = null;
  let watchdog: ReturnType<typeof setTimeout> | null = null;
  let nextId = 1;

  function arm(): void {
    if (watchdog !== null) {
      clearTimeout(watchdog);
      watchdog = null;
    }

    if (waiting.size > 0) {
      watchdog = setTimeout(stall, options.timeoutMs);
    }
  }

  function dropWorker(): Waiting[] {
    link?.terminate();
    link = null;

    const lost = [...waiting.values()];

    waiting.clear();
    arm();

    return lost;
  }

  /* the oldest request is the one that was running */
  function stall(): void {
    const [running, ...queued] = dropWorker();

    if (running !== undefined) {
      hung.add(running.key);
      running.settle(null);
    }

    queued.forEach((entry) => entry.settle(null));
  }

  function crash(): void {
    dropWorker().forEach((entry) => entry.settle(null));
  }

  function onResponse(response: HighlightResponse): void {
    const entry = waiting.get(response.id);

    if (entry !== undefined) {
      waiting.delete(response.id);
      arm();
      entry.settle(response.spans);
    }
  }

  return {
    spans(text, query) {
      const key = keyOf(query);

      if (hung.has(key)) {
        return Promise.resolve(null);
      }

      return new Promise((resolve) => {
        const id = nextId;

        nextId += 1;
        waiting.set(id, { key, settle: resolve });

        try {
          link ??= options.spawn({ onResponse, onCrash: crash });
          link.send({ id, text, query });
        } catch (error) {
          console.warn("zenro: search highlighting could not start", error);
          waiting.delete(id);
          resolve(null);
          return;
        }

        arm();
      });
    },
  };
}
