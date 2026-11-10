import { attemptOrder } from "./pairing-routes.ts";

export type RouteBook = {
  /* the saved address; requests are built against it */
  primary: string;
  routes(): readonly string[];
  last(): string | undefined;
  used(origin: string): void;
};

/* any answer proves the address is reachable */
export function routedFetch(book: RouteBook, inner: typeof fetch): typeof fetch {
  let timedOut: string | null = null;

  return async (input, init) => {
    if (typeof input !== "string" || !input.startsWith(`${book.primary}/`)) {
      return inner(input, init);
    }

    const path = input.slice(book.primary.length);
    const method = (init?.method ?? "GET").toUpperCase();
    const replayable = method === "GET" || method === "HEAD";
    let failure: unknown;

    for (const origin of attemptOrder(book.routes(), book.last(), timedOut)) {
      try {
        const response = await inner(`${origin}${path}`, init);

        timedOut = null;
        book.used(origin);
        return response;
      } catch (error) {
        if (init?.signal?.aborted === true) {
          timedOut = isTimeout(init.signal) ? origin : timedOut;
          throw error;
        }

        /* a sent write must not repeat elsewhere */
        if (!replayable) {
          timedOut = origin;
          throw error;
        }

        failure = error;
      }
    }

    throw failure;
  };
}

function isTimeout(signal: AbortSignal): boolean {
  const reason: unknown = signal.reason;

  return reason instanceof Error && reason.name === "TimeoutError";
}
