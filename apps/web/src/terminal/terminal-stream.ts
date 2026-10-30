import { openSseLoop, type SseOutcome } from "../api/sse-reconnect.ts";
import type { StopStream } from "../api/markhor-api.ts";
import { newTracker, resumeOffset } from "./terminal-stream-tracker.ts";
import { onRecord, type Session, type TerminalStreamHandlers } from "./terminal-stream-records.ts";

export type { TerminalStreamHandlers } from "./terminal-stream-records.ts";

export type TerminalStreamOptions = {
  baseUrl: string;
  token: () => string | null;
  fetch: typeof fetch;
  terminalId: string;
  handlers: TerminalStreamHandlers;
  sleep?: (ms: number, signal: AbortSignal) => Promise<void>;
  isOnline?: () => boolean;
};

function statusOutcome(status: number, handlers: TerminalStreamHandlers): SseOutcome | null {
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

function requestHeaders(token: string | null): Headers {
  const headers = new Headers({ Accept: "text/event-stream" });

  if (token) {
    headers.set("Authorization", `Bearer ${token}`);
  }

  return headers;
}

export function openTerminalStream(options: TerminalStreamOptions): StopStream {
  const session: Session = { tracker: newTracker() };
  const { handlers } = options;
  const path = `/v1/terminals/${encodeURIComponent(options.terminalId)}/output`;

  return openSseLoop({
    fetch: options.fetch,
    sleep: options.sleep,
    isOnline: options.isOnline,
    url: () => `${options.baseUrl}${path}?after=${resumeOffset(session.tracker)}`,
    headers: () => requestHeaders(options.token()),
    onRecord: (record) => onRecord(record, handlers, session),
    onStatus: (status) => statusOutcome(status, handlers),
    onState: (state) => handlers.onState(state),
  });
}
