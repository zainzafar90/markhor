import { parseJsonText } from "../contract/contract-reader.ts";
import { readEvent } from "../contract/event-contract.ts";
import { readResyncRequired } from "../contract/resync-contract.ts";
import { backoffDelayMs } from "./retry-backoff.ts";
import { createSseParser, type SseRecord } from "./sse-parser.ts";
import type { StopStream, StreamHandlers } from "./zenro-api.ts";

const HEARTBEAT_TIMEOUT_MS = 45_000;

export type EventStreamOptions = {
  baseUrl: string;
  token: () => string | null;
  fetch: typeof fetch;
  after: number;
  handlers: StreamHandlers;
  sleep?: (ms: number, signal: AbortSignal) => Promise<void>;
  heartbeatTimeoutMs?: number;
  isOnline?: () => boolean;
};

type Outcome = "stop" | "retry" | "retry_fresh";

type Cursor = { lastEventId: string | null };

function abortableSleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, ms);

    signal.addEventListener("abort", () => {
      clearTimeout(timer);
      resolve();
    });
  });
}

function requestHeaders(options: EventStreamOptions, cursor: Cursor): Headers {
  const headers = new Headers({ Accept: "text/event-stream" });
  const token = options.token();

  if (token) {
    headers.set("Authorization", `Bearer ${token}`);
  }

  if (cursor.lastEventId !== null) {
    headers.set("Last-Event-ID", cursor.lastEventId);
  }

  return headers;
}

/* returns "stop" when the stream must not reconnect */
function handleRecord(record: SseRecord, handlers: StreamHandlers, cursor: Cursor): Outcome | null {
  if (record.kind === "comment" || record.event === "heartbeat") {
    return null;
  }

  if (record.event === "resync_required") {
    const resync = parseJsonText(readResyncRequired, record.data);

    handlers.onResync(resync.ok ? resync.value.reason : `invalid resync body: ${resync.error}`);
    return "stop";
  }

  const event = parseJsonText(readEvent, record.data);

  if (!event.ok) {
    console.error("zenro: event violates the contract", { id: record.id, error: event.error });
    handlers.onResync(`invalid event ${record.id ?? "without id"}`);
    return "stop";
  }

  handlers.onEvent(event.value);
  cursor.lastEventId = record.id ?? String(event.value.seq);
  return null;
}

async function readBody(
  body: ReadableStream<Uint8Array>,
  options: EventStreamOptions,
  cursor: Cursor,
  abort: () => void,
): Promise<Outcome> {
  const reader = body.getReader();
  const decoder = new TextDecoder();
  const parser = createSseParser();
  const timeoutMs = options.heartbeatTimeoutMs ?? HEARTBEAT_TIMEOUT_MS;
  let watchdog = setTimeout(abort, timeoutMs);

  try {
    while (true) {
      const chunk = await reader.read();

      if (chunk.done) {
        return "retry_fresh";
      }

      clearTimeout(watchdog);
      watchdog = setTimeout(abort, timeoutMs);

      for (const record of parser.feed(decoder.decode(chunk.value, { stream: true }))) {
        if (handleRecord(record, options.handlers, cursor) === "stop") {
          return "stop";
        }
      }
    }
  } catch {
    return "retry_fresh";
  } finally {
    clearTimeout(watchdog);
    reader.releaseLock();
  }
}

async function connectOnce(
  options: EventStreamOptions,
  cursor: Cursor,
  signal: AbortSignal,
): Promise<Outcome> {
  const connection = new AbortController();
  const abort = (): void => connection.abort();
  const after = cursor.lastEventId ?? String(options.after);

  signal.addEventListener("abort", abort);

  try {
    const response = await options.fetch(
      `${options.baseUrl}/v1/events?after=${encodeURIComponent(after)}`,
      {
        headers: requestHeaders(options, cursor),
        signal: connection.signal,
      },
    );

    if (response.status === 401) {
      options.handlers.onUnauthorized();
      return "stop";
    }

    if (!response.ok || !response.body) {
      return "retry";
    }

    options.handlers.onConnection("connected");

    return await readBody(response.body, options, cursor, abort);
  } catch {
    return "retry";
  } finally {
    signal.removeEventListener("abort", abort);
    connection.abort();
  }
}

async function runStream(options: EventStreamOptions, signal: AbortSignal): Promise<void> {
  const cursor: Cursor = { lastEventId: null };
  const sleep = options.sleep ?? abortableSleep;
  const isOnline = options.isOnline ?? (() => globalThis.navigator?.onLine ?? true);
  let attempt = 0;

  while (!signal.aborted) {
    const outcome = await connectOnce(options, cursor, signal);

    if (outcome === "stop" || signal.aborted) {
      return;
    }

    /* a stream that connected resets backoff */
    attempt = outcome === "retry_fresh" ? 0 : attempt;
    options.handlers.onConnection(isOnline() ? "reconnecting" : "offline");

    await sleep(backoffDelayMs(attempt), signal);
    attempt += 1;
  }
}

export function openEventStream(options: EventStreamOptions): StopStream {
  const controller = new AbortController();

  void runStream(options, controller.signal);

  return () => controller.abort();
}
