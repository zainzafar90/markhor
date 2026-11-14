import { parseJsonText } from "../contract/contract-reader.ts";
import { readEvent } from "../contract/run/event-contract.ts";
import { readToolOutputFrame } from "../contract/run/tool-output-contract.ts";
import { readCloneProgressFrame } from "../contract/workspace/clone/clone-progress-contract.ts";
import { readBackgroundTasksUpdate } from "../contract/background/background-tasks-contract.ts";
import { readResyncRequired } from "../contract/conversation/resync-contract.ts";
import { openSseLoop, type SseOutcome } from "./sse-reconnect.ts";
import type { SseContent } from "./sse-parser.ts";
import type { StreamHandlers } from "./markhor-api.ts";
import type { StopStream } from "./stream-state.ts";

type EventStreamOptions = {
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
  const headers = new Headers({
    Accept:
      "text/event-stream; markhor-worktrees=1; markhor-live-output=1; markhor-clone-progress=1; markhor-background-tasks=1",
  });
  const token = options.token();

  if (token) {
    headers.set("Authorization", `Bearer ${token}`);
  }

  if (cursor.lastEventId !== null) {
    headers.set("Last-Event-ID", cursor.lastEventId);
  }

  return headers;
}

/* live frames never force a resync */
function handleLiveOutput(
  record: Extract<SseContent, { kind: "message" }>,
  handlers: StreamHandlers,
): void {
  const frame = parseJsonText(readToolOutputFrame, record.data);

  if (!frame.ok) {
    console.error("markhor: live output violates the contract", { error: frame.error });
    return;
  }

  handlers.onToolOutput?.({ ...frame.value, replace: record.event === "tool.output_tail" });
}

function handleCloneProgress(
  record: Extract<SseContent, { kind: "message" }>,
  handlers: StreamHandlers,
): void {
  const frame = parseJsonText(readCloneProgressFrame, record.data);

  if (!frame.ok) {
    console.error("markhor: clone progress violates the contract", { error: frame.error });
    return;
  }

  handlers.onCloneProgress?.(frame.value);
}

function handleBackgroundTasks(
  record: Extract<SseContent, { kind: "message" }>,
  handlers: StreamHandlers,
): void {
  const update = parseJsonText(readBackgroundTasksUpdate, record.data);

  if (!update.ok) {
    console.error("markhor: background tasks violate the contract", { error: update.error });
    return;
  }

  handlers.onBackgroundTasks?.(update.value);
}

const skippedTypes = new Set<string>();

/* a newer server may emit types this build lacks */
function skipUnknown(type: string): void {
  if (!skippedTypes.has(type)) {
    skippedTypes.add(type);
    console.debug("markhor: skipping unknown event type", { type });
  }
}

/* returns "stop" when the stream must not reconnect */
function handleRecord(
  record: SseContent,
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

  if (record.event === "tool.output" || record.event === "tool.output_tail") {
    handleLiveOutput(record, handlers);
    return null;
  }

  if (record.event === "project.clone_progress") {
    handleCloneProgress(record, handlers);
    return null;
  }

  if (record.event === "conversation.background_tasks") {
    handleBackgroundTasks(record, handlers);
    return null;
  }

  const event = parseJsonText(readEvent, record.data);

  if (!event.ok && event.unknownType !== undefined) {
    skipUnknown(event.unknownType);

    /* the cursor moves on, so a reconnect never replays it */
    cursor.lastEventId = record.id ?? cursor.lastEventId;
    return null;
  }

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
    onChunk: () => handlers.onActivity?.(),
    onRecord: (record) => handleRecord(record, handlers, cursor),
    batch: (apply) => handlers.batch(apply),
    onStatus: (status) => {
      if (status !== 401) {
        return null;
      }

      handlers.onUnauthorized();
      return "stop";
    },
    onState: (state, retryInMs) => handlers.onConnection(state, retryInMs),
  });
}
