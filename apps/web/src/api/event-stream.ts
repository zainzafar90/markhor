import { parseJsonText } from "../contract/contract-reader.ts";
import { readEvent } from "../contract/event-contract.ts";
import { readResyncRequired } from "../contract/resync-contract.ts";
import { openSseLoop, type SseOutcome } from "./sse-reconnect.ts";
import type { SseRecord } from "./sse-parser.ts";
import type { StopStream, StreamHandlers } from "./markhor-api.ts";

export type EventStreamOptions = {
  baseUrl: string;
  token: () => string | null;
  fetch: typeof fetch;
  after: number;
  handlers: StreamHandlers;
  sleep?: (ms: number, signal: AbortSignal) => Promise<void>;
  isOnline?: () => boolean;
};

type Cursor = { lastEventId: string | null };

function requestHeaders(options: EventStreamOptions, cursor: Cursor): Headers {
  const headers = new Headers({ Accept: "text/event-stream; markhor-worktrees=1; zenro-worktrees=1" });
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
function handleRecord(
  record: SseRecord,
  handlers: StreamHandlers,
  cursor: Cursor,
): SseOutcome | null {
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
    console.error("markhor: event violates the contract", { id: record.id, error: event.error });
    handlers.onResync(`invalid event ${record.id ?? "without id"}`);
    return "stop";
  }

  handlers.onEvent(event.value);
  cursor.lastEventId = record.id ?? String(event.value.seq);
  return null;
}

export function openEventStream(options: EventStreamOptions): StopStream {
  const cursor: Cursor = { lastEventId: null };
  const { handlers } = options;

  return openSseLoop({
    fetch: options.fetch,
    sleep: options.sleep,
    isOnline: options.isOnline,
    url: () => {
      const after = cursor.lastEventId ?? String(options.after);

      return `${options.baseUrl}/v1/events?after=${encodeURIComponent(after)}`;
    },
    headers: () => requestHeaders(options, cursor),
    onRecord: (record) => handleRecord(record, handlers, cursor),
    batch: (apply) => handlers.batch(apply),
    onStatus: (status) => {
      if (status !== 401) {
        return null;
      }

      handlers.onUnauthorized();
      return "stop";
    },
    onState: (state) => handlers.onConnection(state),
  });
}
