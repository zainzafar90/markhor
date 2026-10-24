import {
  readApprovalRequested,
  readApprovalResolved,
  type ApprovalRequested,
  type ApprovalResolved,
} from "./approval-contract.ts";
import { RUN_END_STATUSES, type RunEndStatus } from "./block-contract.ts";
import { readAcceptedCommand, type AcceptedCommand } from "./command-contract.ts";
import { fail, readExact, readNullableUuid, readTag, readUuid } from "./contract-reader.ts";
import { HARNESSES, type Harness } from "./harness-contract.ts";
import { RESOLVE_ACTIONS, type ResolveAction } from "./reply-contract.ts";

export type Usage = {
  input_tokens: number;
  output_tokens: number;
  cache_read_tokens: number | null;
  cache_write_tokens: number | null;
};

export type EventBody =
  | {
      type: "conversation.created";
      data: { title: string; default_model: string; cwd: string; harness: Harness };
    }
  | { type: "command.accepted"; data: AcceptedCommand }
  | { type: "command.resolved"; data: { action: ResolveAction } }
  | { type: "queue.paused" | "queue.resumed"; data: { reason: string } }
  | { type: "run.started"; data: { native_session_id: string; model: string } }
  | { type: "run.text" | "run.reasoning"; data: { block_id: string; text: string } }
  | {
      type: "run.tool_call";
      data: { tool_id: string; name: string; input_preview: string; input_blob_id: string | null };
    }
  | {
      type: "run.tool_result";
      data: { tool_id: string; is_error: boolean; output_preview: string; blob_id: string | null };
    }
  | { type: "run.usage"; data: Usage }
  | { type: "run.ended"; data: { status: RunEndStatus; error: string | null } }
  | { type: "run.dispatch_unknown"; data: { reason: string } }
  | { type: "run.approval_requested"; data: ApprovalRequested }
  | { type: "run.approval_resolved"; data: ApprovalResolved };

export type ZenroEvent = {
  environment_id: string;
  journal_generation: number;
  seq: number;
  conversation_id: string;
  run_id: string | null;
  command_id: string | null;
  at: string;
} & EventBody;

export type ResyncRequired = {
  environment_id: string;
  journal_generation: number;
  reason: string;
};

const ENVELOPE_KEYS = [
  "environment_id",
  "journal_generation",
  "seq",
  "conversation_id",
  "run_id",
  "command_id",
  "at",
  "type",
  "data",
];

function readUsage(value: unknown, path: string): Usage {
  const usage = readExact(value, path, [
    "input_tokens",
    "output_tokens",
    "cache_read_tokens",
    "cache_write_tokens",
  ]);

  return {
    input_tokens: usage.uint("input_tokens"),
    output_tokens: usage.uint("output_tokens"),
    cache_read_tokens: usage.nullableUint("cache_read_tokens"),
    cache_write_tokens: usage.nullableUint("cache_write_tokens"),
  };
}

function readBody(type: string, value: unknown): EventBody {
  const path = "event.data";
  const exact = (keys: readonly string[]) => readExact(value, path, keys);

  switch (type) {
    case "conversation.created": {
      const data = exact(["title", "default_model", "cwd", "harness"]);
      return {
        type,
        data: {
          title: data.str("title"),
          default_model: data.str("default_model"),
          cwd: data.str("cwd"),
          harness: data.oneOf("harness", HARNESSES),
        },
      };
    }
    case "command.accepted": {
      return { type, data: readAcceptedCommand(value, path) };
    }
    case "command.resolved": {
      return { type, data: { action: exact(["action"]).oneOf("action", RESOLVE_ACTIONS) } };
    }
    case "queue.paused":
    case "queue.resumed":
    case "run.dispatch_unknown": {
      return { type, data: { reason: exact(["reason"]).str("reason") } };
    }
    case "run.started": {
      const data = exact(["native_session_id", "model"]);
      return {
        type,
        data: { native_session_id: data.str("native_session_id"), model: data.str("model") },
      };
    }
    case "run.text":
    case "run.reasoning": {
      const data = exact(["block_id", "text"]);
      return { type, data: { block_id: data.str("block_id"), text: data.str("text") } };
    }
    case "run.tool_call": {
      const data = exact(["tool_id", "name", "input_preview", "input_blob_id"]);
      return {
        type,
        data: {
          tool_id: data.str("tool_id"),
          name: data.str("name"),
          input_preview: data.str("input_preview"),
          input_blob_id: data.nullableStr("input_blob_id"),
        },
      };
    }
    case "run.tool_result": {
      const data = exact(["tool_id", "is_error", "output_preview", "blob_id"]);
      return {
        type,
        data: {
          tool_id: data.str("tool_id"),
          is_error: data.bool("is_error"),
          output_preview: data.str("output_preview"),
          blob_id: data.nullableStr("blob_id"),
        },
      };
    }
    case "run.usage": {
      return { type, data: readUsage(value, path) };
    }
    case "run.ended": {
      const data = exact(["status", "error"]);
      return {
        type,
        data: { status: data.oneOf("status", RUN_END_STATUSES), error: data.nullableStr("error") },
      };
    }
    case "run.approval_requested": {
      return { type, data: readApprovalRequested(value, path) };
    }
    case "run.approval_resolved": {
      return { type, data: readApprovalResolved(value, path) };
    }
    default: {
      return fail("event.type", `unknown event type "${type}"`);
    }
  }
}

export function readEvent(value: unknown): ZenroEvent {
  const envelope = readExact(value, "event", ENVELOPE_KEYS);

  return {
    environment_id: readUuid(envelope, "environment_id"),
    journal_generation: envelope.uint("journal_generation"),
    seq: envelope.uint("seq"),
    conversation_id: readUuid(envelope, "conversation_id"),
    run_id: readNullableUuid(envelope, "run_id"),
    command_id: readNullableUuid(envelope, "command_id"),
    at: envelope.str("at"),
    ...readBody(readTag(value, "event", "type"), envelope.raw("data")),
  };
}

export function readResyncRequired(value: unknown): ResyncRequired {
  const resync = readExact(value, "resync", ["environment_id", "journal_generation", "reason"]);

  return {
    environment_id: readUuid(resync, "environment_id"),
    journal_generation: resync.uint("journal_generation"),
    reason: resync.str("reason"),
  };
}
