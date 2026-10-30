import { createSseParser } from "../../../apps/web/src/api/sse-parser.ts";
import { decodeTerminalEvent, type TerminalEvent } from "./bench-terminal-events.ts";
import type { MarkhorServer } from "./bench-server.ts";

const WAIT_MS = 30_000;
const WINDOW_CHARS = 256;

type Waiter = {
  match: (event: TerminalEvent) => boolean;
  done: (event: TerminalEvent) => void;
};

/* one attached SSE viewer; events carry their arrival time */
export type Viewer = {
  events: TerminalEvent[];
  /* the last characters shown, across events */
  window(): string;
  /* resolves with the first later event that matches; rejects on timeout */
  next(match: (event: TerminalEvent) => boolean, timeoutMs?: number): Promise<TerminalEvent>;
  close(): void;
};

function pump(
  body: ReadableStream<Uint8Array>,
  onEvent: (event: TerminalEvent) => void,
  onEnd: (error: unknown) => void,
): void {
  const parser = createSseParser();
  const decoder = new TextDecoder();
  const reader = body.getReader();
  const read = async (): Promise<void> => {
    for (;;) {
      const chunk = await reader.read();

      if (chunk.done) {
        return;
      }

      for (const record of parser.feed(decoder.decode(chunk.value, { stream: true }))) {
        const event = decodeTerminalEvent(record, performance.now());

        if (event !== null) {
          onEvent(event);
        }
      }
    }
  };

  read().then(
    () => onEnd(null),
    (error: unknown) => onEnd(error),
  );
}

/* resolves once the stream answered 200; the first event may follow */
export async function attachViewer(
  server: MarkhorServer,
  terminal: string,
  after: number | null = null,
): Promise<Viewer> {
  const controller = new AbortController();
  const query = after === null ? "" : `?after=${after}`;
  const response = await fetch(`${server.origin}/v1/terminals/${terminal}/output${query}`, {
    headers: { Authorization: `Bearer ${server.token}` },
    signal: controller.signal,
  });

  if (!response.ok || response.body === null) {
    throw new Error(`attach ${terminal}: HTTP ${response.status}: ${await response.text()}`);
  }

  const events: TerminalEvent[] = [];
  const waiters = new Set<Waiter>();
  let window = "";

  pump(
    response.body,
    (event) => {
      events.push(event);
      window = (window + event.tail).slice(-WINDOW_CHARS);

      for (const waiter of waiters) {
        if (waiter.match(event)) {
          waiters.delete(waiter);
          waiter.done(event);
        }
      }
    },
    (error) => {
      if (error !== null && !controller.signal.aborted) {
        console.error("bench: terminal stream failed", error);
      }
    },
  );

  return {
    events,
    window: () => window,
    next(match, timeoutMs = WAIT_MS) {
      return new Promise((resolve, reject) => {
        const timer = setTimeout(() => {
          waiters.delete(waiter);
          reject(new Error(`no matching terminal event in ${timeoutMs} ms; window ${window}`));
        }, timeoutMs);
        const waiter: Waiter = {
          match,
          done: (event) => {
            clearTimeout(timer);
            resolve(event);
          },
        };

        waiters.add(waiter);
      });
    },
    close: () => controller.abort(),
  };
}

/* resolves once the window shows text, even if it is already there */
export async function windowShows(
  viewer: Viewer,
  text: string,
  timeoutMs: number = WAIT_MS,
): Promise<void> {
  if (viewer.window().includes(text)) {
    return;
  }

  await viewer.next(() => viewer.window().includes(text), timeoutMs);
}
