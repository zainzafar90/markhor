import { attemptOrder } from "./pairing-routes.ts";

export type RouteBook = {
  /* the saved address; requests are built against it */
  primary: string;
  routes(): readonly string[];
  last(): string | undefined;
  used(origin: string): void;
};

/* headers prove reach; failed body demotes */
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
        return watchBody(response, () => {
          if (init?.signal?.aborted !== true || isTimeout(init.signal)) {
            timedOut = origin;
          }
        });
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

function watchBody(response: Response, onFail: () => void): Response {
  if (response.body === null) {
    return response;
  }

  const reader = response.body.getReader();
  const body = new ReadableStream<Uint8Array>({
    async pull(controller) {
      try {
        const chunk = await reader.read();

        if (chunk.done) {
          controller.close();
        } else {
          controller.enqueue(chunk.value);
        }
      } catch (error) {
        onFail();
        controller.error(error);
      }
    },
    cancel: (reason) => reader.cancel(reason),
  });

  const wrapped = new Response(body, {
    status: response.status,
    statusText: response.statusText,
    headers: response.headers,
  });

  Object.defineProperty(wrapped, "url", { value: response.url });
  Object.defineProperty(wrapped, "redirected", { value: response.redirected });
  return wrapped;
}
