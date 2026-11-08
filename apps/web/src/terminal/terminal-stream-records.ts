import type { SseContent } from "../api/sse-parser.ts";
import type { SseOutcome } from "../api/sse-reconnect.ts";
import type { ConnectionState } from "../api/stream-state.ts";
import { parseJsonText } from "../contract/contract-reader.ts";
import {
  readOutputChunk,
  readOutputSnapshot,
  readTerminalEnd,
  type TerminalEnd,
} from "../contract/workspace/terminal-contract.ts";
import { decodeBase64 } from "./terminal-base64.ts";
import { acceptChunk, acceptSnapshot, type StreamTracker } from "./terminal-stream-tracker.ts";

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
  /* contract violation: retrying repeats it */
  onFailed(message: string): void;
};

export type Session = { tracker: StreamTracker };

function parsed<T>(
  read: (value: unknown) => T,
  record: SseContent,
  handlers: TerminalStreamHandlers,
) {
  const result = parseJsonText(read, record.kind === "message" ? record.data : "");

  if (!result.ok) {
    handlers.onFailed(`terminal stream violates the contract (${result.error})`);
  }

  return result.ok ? result.value : null;
}

function decoded(data: string, handlers: TerminalStreamHandlers): Uint8Array | null {
  try {
    return decodeBase64(data);
  } catch {
    handlers.onFailed("terminal output is not valid base64");
    return null;
  }
}

function onOutput(
  record: SseContent,
  handlers: TerminalStreamHandlers,
  session: Session,
): SseOutcome | null {
  const chunk = parsed(readOutputChunk, record, handlers);
  const bytes = chunk === null ? null : decoded(chunk.data, handlers);

  if (chunk === null || bytes === null) {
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

function onSnapshot(
  record: SseContent,
  handlers: TerminalStreamHandlers,
  session: Session,
): SseOutcome | null {
  const snapshot = parsed(readOutputSnapshot, record, handlers);
  const bytes = snapshot === null ? null : decoded(snapshot.data, handlers);

  if (snapshot === null || bytes === null) {
    return "stop";
  }

  const next = acceptSnapshot({ offset: snapshot.offset, dropped: snapshot.dropped, bytes });

  session.tracker = next.tracker;
  handlers.onReset(next.action.bytes, next.action.dropped);

  return null;
}

/* a non-null outcome ends this connection */
export function onRecord(
  record: SseContent,
  handlers: TerminalStreamHandlers,
  session: Session,
): SseOutcome | null {
  if (record.kind === "comment") {
    return null;
  }

  if (record.event === "output") {
    return onOutput(record, handlers, session);
  }

  if (record.event === "snapshot") {
    return onSnapshot(record, handlers, session);
  }

  if (record.event === "ended") {
    const end = parsed(readTerminalEnd, record, handlers);

    if (end !== null) {
      handlers.onEnded(end);
    }

    return "stop";
  }

  return null;
}
