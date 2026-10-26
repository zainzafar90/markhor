import { backoffDelayMs } from "../api/retry-backoff.ts";
import { createSseParser, type SseRecord } from "../api/sse-parser.ts";
import type { ConnectionState, StopStream } from "../api/zenro-api.ts";
import { parseJsonText } from "../contract/contract-reader.ts";
import {
  readOutputChunk,
  readOutputSnapshot,
  readTerminalEnd,
  type TerminalEnd,
} from "../contract/terminal-contract.ts";
import { decodeBase64 } from "./terminal-base64.ts";
import {
  acceptChunk,
  acceptSnapshot,
  newTracker,
  resumeOffset,
  type StreamTracker,
} from "./terminal-stream-tracker.ts";

/* the server sends a heartbeat well inside this */
const SILENCE_MS = 45_000;

export type TerminalStreamHandlers = {
  onWrite(bytes: Uint8Array): void;
  onReset(bytes: Uint8Array, dropped: boolean): void;
  onEnded(end: TerminalEnd): void;
  onState(state: ConnectionState): void;
  /* 404: the server no longer has it */
  onGone(): void;
  /* 403: terminal access is off for this device */
  onOff(): void;
  onUnauthorized(): void;
  /* the server broke the contract; retrying would repeat it */
  onFailed(message: string): void;
};

export type TerminalStreamOptions = {
  baseUrl: string;
  token: () => string | null;
  fetch: typeof fetch;
  terminalId: string;
  handlers: TerminalStreamHandlers;
  sleep?: (ms: number, signal: AbortSignal) => Promise<void>;
  isOnline?: () => boolean;
};

type Outcome = "stop" | "retry" | "retry_fresh";

type Session = { tracker: StreamTracker };

function abortableSleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, ms);

    signal.addEventListener("abort", () => {
      clearTimeout(timer);
      resolve();
    });
  });
}

function parsed<T>(read: (value: unknown) => T, record: SseRecord, options: TerminalStreamOptions) {
  const result = parseJsonText(read, record.kind === "message" ? record.data : "");

  if (!result.ok) {
    options.handlers.onFailed(`terminal stream violates the contract (${result.error})`);
  }

  return result.ok ? result.value : null;
}

function decoded(data: string, options: TerminalStreamOptions): Uint8Array | null {
  try {
    return decodeBase64(data);
  } catch {
    options.handlers.onFailed("terminal output is not valid base64");
    return null;
  }
}

function onRecord(
  record: SseRecord,
  options: TerminalStreamOptions,
  session: Session,
): Outcome | null {
  if (record.kind === "comment") {
    return null;
  }

  const { handlers } = options;

  if (record.event === "output") {
    const chunk = parsed(readOutputChunk, record, options);

    if (chunk === null) {
      return "stop";
    }

    const bytes = decoded(chunk.data, options);

    if (bytes === null) {
      return "stop";
    }

    const next = acceptChunk(session.tracker, { offset: chunk.offset, bytes });

    session.tracker = next.tracker;

    if (next.action.kind === "gap") {
      return "retry_fresh";
    }

    if (next.action.kind === "write") {
      handlers.onWrite(next.action.bytes);
    }

    return null;
  }

  if (record.event === "snapshot") {
    const snapshot = parsed(readOutputSnapshot, record, options);

    if (snapshot === null) {
      return "stop";
    }

    const bytes = decoded(snapshot.data, options);

    if (bytes === null) {
      return "stop";
    }

    const next = acceptSnapshot({ offset: snapshot.offset, dropped: snapshot.dropped, bytes });

    session.tracker = next.tracker;
    handlers.onReset(next.action.bytes, next.action.dropped);
    return null;
  }

  if (record.event === "ended") {
    const end = parsed(readTerminalEnd, record, options);

    if (end !== null) {
      handlers.onEnded(end);
    }

    return "stop";
  }

  return null;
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
        const outcome = onRecord(record, options, session);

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
