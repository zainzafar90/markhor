import type { SubmitCommand } from "../contract/command-contract.ts";
import type { AcceptedReply, ErrorCode } from "../contract/reply-contract.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import type { OutboxClock } from "./send-outbox.ts";
import type { StorageLike } from "./send-record.ts";

export const ENVIRONMENT = "01920000-0000-7000-8000-00000000e001";
export const CONVERSATION = "01920000-0000-7000-8000-00000000c001";

export function memoryStorage(): StorageLike & { items: Map<string, string> } {
  const items = new Map<string, string>();

  return {
    items,
    get length() {
      return items.size;
    },
    key: (index) => [...items.keys()][index] ?? null,
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => {
      items.set(key, value);
    },
    removeItem: (key) => {
      items.delete(key);
    },
  };
}

export function manualClock(): OutboxClock & { advance(ms: number): Promise<void> } {
  let now = 0;
  let timers: Array<{ at: number; run: () => void; id: number }> = [];
  let nextId = 1;

  return {
    now: () => now,
    setTimeout(run, ms) {
      const id = nextId;

      nextId += 1;
      timers.push({ at: now + ms, run, id });
      return id;
    },
    clearTimeout(handle) {
      timers = timers.filter((timer) => timer.id !== handle);
    },
    async advance(ms) {
      now += ms;

      const due = timers.filter((timer) => timer.at <= now);

      timers = timers.filter((timer) => timer.at > now);
      due.forEach((timer) => timer.run());
      await settle();
    },
  };
}

export function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

export function accepted(command: SubmitCommand, replayed: boolean): ApiResult<AcceptedReply> {
  return {
    kind: "ok",
    status: replayed ? 200 : 201,
    value: {
      environment_id: ENVIRONMENT,
      replayed,
      status: "queued",
      receipt: {
        command_id: command.command_id,
        conversation_id: CONVERSATION,
        kind: command.kind,
        fingerprint: "f",
        queue_position: 1,
        seq: 2,
        revision: 1,
        accepted_at: "2026-10-24T03:00:00Z",
        settings_snapshot: { harness: "claude", model: "default", cwd: "/tmp" },
      },
    },
  };
}

export function rejected(
  status: number,
  code: ErrorCode,
  retryAfterMs: number | null = null,
): ApiResult<never> {
  return {
    kind: "rejected",
    status,
    error: { environment_id: ENVIRONMENT, error: code, message: code },
    retryAfterMs,
  };
}

export const UNKNOWN: ApiResult<never> = { kind: "unknown", reason: "network error: test" };

export type ScriptedApi = {
  calls: SubmitCommand[];
  submitCommand(conversationId: string, body: SubmitCommand): Promise<ApiResult<AcceptedReply>>;
};

/* replies in order; each reply may depend on the body */
export function scriptedApi(
  replies: Array<(body: SubmitCommand) => ApiResult<AcceptedReply>>,
): ScriptedApi {
  const calls: SubmitCommand[] = [];

  return {
    calls,
    async submitCommand(_conversationId, body) {
      calls.push(structuredClone(body));

      const reply = replies[calls.length - 1];

      return reply ? reply(body) : UNKNOWN;
    },
  };
}
