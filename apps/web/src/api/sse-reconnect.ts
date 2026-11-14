import { backoffDelayMs } from "./retry-backoff.ts";
import { createSseParser, type SseContent, type SseRecord } from "./sse-parser.ts";
import type { ConnectionState, StopStream } from "./stream-state.ts";

/* server heartbeats arrive well inside this */
const HEARTBEAT_TIMEOUT_MS = 45_000;

export type SseOutcome = "stop" | "retry" | "retry_fresh";

type SseLoop = {
  fetch: typeof fetch;
  sleep?: (ms: number, signal: AbortSignal) => Promise<void>;
  isOnline?: () => boolean;
  url(): string;
  headers(): Headers;
  /* a non-null outcome ends this connection */
  /* any bytes, heartbeats included */
  onChunk?(): void;
  onRecord(record: SseContent): SseOutcome | null;
  batch?(apply: () => SseOutcome | null): SseOutcome | null;
  /* non-null ends attempt before body */
  onStatus(status: number): SseOutcome | null;
  /* retryInMs: the wait before the next attempt */
  onState(state: ConnectionState, retryInMs?: number): void;
};

type Advice = { retryMs: number | undefined };

function abortableSleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, ms);

    signal.addEventListener("abort", () => {
      clearTimeout(timer);
      resolve();
    });
  });
}

function applyRecords(
  records: readonly SseRecord[],
  loop: SseLoop,
  advice: Advice,
): SseOutcome | null {
  for (const record of records) {
    if (record.kind === "retry") {
      advice.retryMs = record.ms;
      continue;
    }

    const outcome = loop.onRecord(record);

    if (outcome !== null) {
      return outcome;
    }
  }

  return null;
}

async function readBody(
  body: ReadableStream<Uint8Array>,
  loop: SseLoop,
  advice: Advice,
  abort: () => void,
): Promise<SseOutcome> {
  const reader = body.getReader();
  const decoder = new TextDecoder();
  const parser = createSseParser();
  let watchdog = setTimeout(abort, HEARTBEAT_TIMEOUT_MS);

  try {
    while (true) {
      const chunk = await reader.read();

      if (chunk.done) {
        return "retry_fresh";
      }

      clearTimeout(watchdog);
      watchdog = setTimeout(abort, HEARTBEAT_TIMEOUT_MS);
      loop.onChunk?.();

      const records = parser.feed(decoder.decode(chunk.value, { stream: true }));
      const outcome =
        loop.batch !== undefined && records.length > 1
          ? loop.batch(() => applyRecords(records, loop, advice))
          : applyRecords(records, loop, advice);

      if (outcome !== null) {
        return outcome;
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
  loop: SseLoop,
  advice: Advice,
  signal: AbortSignal,
): Promise<SseOutcome> {
  const connection = new AbortController();
  const abort = (): void => connection.abort();

  signal.addEventListener("abort", abort);

  try {
    const response = await loop.fetch(loop.url(), {
      headers: loop.headers(),
      signal: connection.signal,
    });
    const refused = loop.onStatus(response.status);

    if (refused !== null) {
      return refused;
    }

    if (!response.ok || !response.body) {
      return "retry";
    }

    loop.onState("connected");

    return await readBody(response.body, loop, advice, abort);
  } catch {
    return "retry";
  } finally {
    signal.removeEventListener("abort", abort);
    connection.abort();
  }
}

async function runLoop(loop: SseLoop, signal: AbortSignal): Promise<void> {
  const sleep = loop.sleep ?? abortableSleep;
  const isOnline = loop.isOnline ?? (() => globalThis.navigator?.onLine ?? true);
  const advice: Advice = { retryMs: undefined };
  let attempt = 0;

  while (!signal.aborted) {
    const outcome = await connectOnce(loop, advice, signal);

    if (outcome === "stop" || signal.aborted) {
      return;
    }

    /* a stream that connected resets backoff */
    attempt = outcome === "retry_fresh" ? 0 : attempt;

    const delay = backoffDelayMs(attempt, advice.retryMs);

    loop.onState(isOnline() ? "reconnecting" : "offline", delay);

    await sleep(delay, signal);
    attempt += 1;
  }
}

export function openSseLoop(loop: SseLoop): StopStream {
  const controller = new AbortController();

  void runLoop(loop, controller.signal);

  return () => controller.abort();
}
