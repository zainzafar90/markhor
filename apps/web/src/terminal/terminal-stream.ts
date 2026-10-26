import { backoffDelayMs } from "../api/retry-backoff.ts";
import { createSseParser } from "../api/sse-parser.ts";
import type { StopStream } from "../api/zenro-api.ts";
import { newTracker, resumeOffset } from "./terminal-stream-tracker.ts";
import {
  onRecord,
  type Outcome,
  type Session,
  type TerminalStreamHandlers,
} from "./terminal-stream-records.ts";

export type { TerminalStreamHandlers } from "./terminal-stream-records.ts";

/* the server sends a heartbeat well inside this */
const SILENCE_MS = 45_000;

export type TerminalStreamOptions = {
  baseUrl: string;
  token: () => string | null;
  fetch: typeof fetch;
  terminalId: string;
  handlers: TerminalStreamHandlers;
  sleep?: (ms: number, signal: AbortSignal) => Promise<void>;
  isOnline?: () => boolean;
};

function abortableSleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, ms);

    signal.addEventListener("abort", () => {
      clearTimeout(timer);
      resolve();
    });
  });
}

async function readBody(
  body: ReadableStream<Uint8Array>,
  options: TerminalStreamOptions,
  session: Session,
  abort: () => void,
): Promise<Outcome> {
  const reader = body.getReader();
  const decoder = new TextDecoder();
  const parser = createSseParser();
  let watchdog = setTimeout(abort, SILENCE_MS);

  try {
    while (true) {
      const chunk = await reader.read();

      if (chunk.done) {
        return "retry_fresh";
      }

      clearTimeout(watchdog);
      watchdog = setTimeout(abort, SILENCE_MS);

      for (const record of parser.feed(decoder.decode(chunk.value, { stream: true }))) {
        const outcome = onRecord(record, options.handlers, session);

        if (outcome !== null) {
          return outcome;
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

function statusOutcome(status: number, options: TerminalStreamOptions): Outcome | null {
  const { handlers } = options;

  if (status === 401) {
    handlers.onUnauthorized();
    return "stop";
  }

  if (status === 403) {
    handlers.onOff();
    return "stop";
  }

  if (status === 404) {
    handlers.onGone();
    return "stop";
  }

  return null;
}

async function connectOnce(
  options: TerminalStreamOptions,
  session: Session,
  signal: AbortSignal,
): Promise<Outcome> {
  const connection = new AbortController();
  const abort = (): void => connection.abort();
  const headers = new Headers({ Accept: "text/event-stream" });
  const token = options.token();
  const path = `/v1/terminals/${encodeURIComponent(options.terminalId)}/output`;

  if (token) {
    headers.set("Authorization", `Bearer ${token}`);
  }

  signal.addEventListener("abort", abort);

  try {
    const url = `${options.baseUrl}${path}?after=${resumeOffset(session.tracker)}`;
    const response = await options.fetch(url, { headers, signal: connection.signal });
    const refused = statusOutcome(response.status, options);

    if (refused !== null) {
      return refused;
    }

    if (!response.ok || !response.body) {
      return "retry";
    }

    options.handlers.onState("connected");

    return await readBody(response.body, options, session, abort);
  } catch {
    return "retry";
  } finally {
    signal.removeEventListener("abort", abort);
    connection.abort();
  }
}

async function runStream(options: TerminalStreamOptions, signal: AbortSignal): Promise<void> {
  const session: Session = { tracker: newTracker() };
  const sleep = options.sleep ?? abortableSleep;
  const isOnline = options.isOnline ?? (() => globalThis.navigator?.onLine ?? true);
  let attempt = 0;

  while (!signal.aborted) {
    const outcome = await connectOnce(options, session, signal);

    if (outcome === "stop" || signal.aborted) {
      return;
    }

    attempt = outcome === "retry_fresh" ? 0 : attempt;
    options.handlers.onState(isOnline() ? "reconnecting" : "offline");

    await sleep(backoffDelayMs(attempt), signal);
    attempt += 1;
  }
}

export function openTerminalStream(options: TerminalStreamOptions): StopStream {
  const controller = new AbortController();

  void runStream(options, controller.signal);

  return () => controller.abort();
}
