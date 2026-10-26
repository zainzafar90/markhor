import {
  readApprovalRequested,
  readApprovalResolved,
  type ApprovalRequested,
  type ApprovalResolved,
} from "./approval-contract.ts";
import { readBookmarkedEvent, type BookmarkChange } from "./bookmark-contract.ts";
import { readCheckpointCaptured, type CheckpointFacts } from "./checkpoint-contract.ts";
import { readAcceptedCommand, type AcceptedCommand } from "./command-contract.ts";
import { readContextEvent, type ContextEventBody } from "./context-contract.ts";
import { fail, readExact, readNullableUuid, readTag, readUuid } from "./contract-reader.ts";
import {
  readConversationEvent,
  type ConversationEventBody,
} from "./conversation-event-contract.ts";
import { importEventType, readImportEvent, type ImportEventBody } from "./import-event-contract.ts";
import { readQuestionEvent, type QuestionEventBody } from "./question-contract.ts";
import { readRewindEvent, rewindEventType, type RewindEventBody } from "./rewind-event-contract.ts";
import { readQueueEvent, type QueueEventBody } from "./queue-edit-contract.ts";
import {
  readWaveFourEvent,
  waveFourEventType,
  type WaveFourEventBody,
} from "./pull-request-event-contract.ts";
import { readReconciled, type Reconciled } from "./reconcile-contract.ts";
import { RESOLVE_ACTIONS, type ResolveAction } from "./reply-contract.ts";
import { readRunEndEvent, type RunEndEventBody } from "./run-end-contract.ts";
import { readSteerEvent, type SteerEventBody } from "./steer-event-contract.ts";
import { readToolEvent, type ToolEventBody } from "./tool-event-contract.ts";
import { readUsage, type Usage } from "./usage-contract.ts";
import { readUsageLimits, type UsageLimits } from "./usage-limits-contract.ts";
import {
  readWorkspaceEvent,
  workspaceEventType,
  type WorkspaceEventBody,
} from "./workspace-event-contract.ts";

export type EventBody =
  | ConversationEventBody
  | { type: "message.bookmarked"; data: BookmarkChange }
  | { type: "checkpoint.captured"; data: CheckpointFacts }
  | { type: "command.accepted"; data: AcceptedCommand }
  | { type: "command.resolved"; data: { action: ResolveAction } }
  | SteerEventBody
  | { type: "queue.paused" | "queue.resumed"; data: { reason: string } }
  | { type: "run.started"; data: { native_session_id: string; model: string } }
  | { type: "run.text" | "run.reasoning"; data: { block_id: string; text: string } }
  | ToolEventBody
  | ImportEventBody
  | { type: "run.usage"; data: Usage }
  | ContextEventBody
  | { type: "usage.limits_observed"; data: UsageLimits }
  | RunEndEventBody
  | { type: "run.dispatch_unknown"; data: { reason: string } }
  | { type: "run.reconciled"; data: Reconciled }
  | { type: "run.approval_requested"; data: ApprovalRequested }
  | { type: "run.approval_resolved"; data: ApprovalResolved }
  | QuestionEventBody
  | QueueEventBody
  | RewindEventBody
  | WaveFourEventBody
  | WorkspaceEventBody;

export type ZenroEvent = {
  environment_id: string;
  journal_generation: number;
  seq: number;
  /* null for project.* and usage.limits_observed */
  conversation_id: string | null;
  run_id: string | null;
  command_id: string | null;
  at: string;
} & EventBody;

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

function readBody(type: string, value: unknown): EventBody {
  const path = "event.data";
  const exact = (keys: readonly string[]) => readExact(value, path, keys);

  switch (type) {
    case "conversation.created":
    case "conversation.titled":
    case "conversation.marked":
    case "conversation.settings_changed":
    case "conversation.parked_reply": {
      return readConversationEvent(type, value, path);
    }
    case "message.bookmarked": {
      return { type, data: readBookmarkedEvent(value, path) };
    }
    case "checkpoint.captured": {
      return { type, data: readCheckpointCaptured(value, path) };
    }
    case "command.accepted": {
      return { type, data: readAcceptedCommand(value, path) };
    }
    case "command.resolved": {
      return { type, data: { action: exact(["action"]).oneOf("action", RESOLVE_ACTIONS) } };
    }
    case "command.requeued":
    case "command.promoted":
    case "run.steer_delivered": {
      return readSteerEvent(type, value, path);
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
    case "run.tool_call":
    case "run.tool_result": {
      return readToolEvent(type, value, path);
    }
    case "run.usage": {
      return { type, data: readUsage(value, path) };
    }
    case "run.context":
    case "run.compacted": {
      return readContextEvent(type, value, path);
    }
    case "usage.limits_observed": {
      return { type, data: readUsageLimits(value, path) };
    }
    case "run.ended":
    case "run.notice": {
      return readRunEndEvent(type, value, path);
    }
    case "run.reconciled": {
      return { type, data: readReconciled(value, path) };
    }
    case "run.approval_requested": {
      return { type, data: readApprovalRequested(value, path) };
    }
    case "run.approval_resolved": {
      return { type, data: readApprovalResolved(value, path) };
    }
    case "run.question_asked":
    case "run.question_answered": {
      return readQuestionEvent(type, value, path);
    }
    case "command.edited":
    case "queue.reordered": {
      return readQueueEvent(type, value, path);
    }
    default: {
      const imported = importEventType(type);

      if (imported !== undefined) {
        return readImportEvent(imported, value, path);
      }

      const rewind = rewindEventType(type);

      if (rewind !== undefined) {
        return readRewindEvent(rewind, value, path);
      }

      const waveFour = waveFourEventType(type);

      if (waveFour !== undefined) {
        return readWaveFourEvent(waveFour, value, path);
      }

      const workspace = workspaceEventType(type);

      if (workspace === undefined) {
        return fail("event.type", `unknown event type "${type}"`);
      }

      return readWorkspaceEvent(workspace, value, path);
    }
  }
}

export function readEvent(value: unknown): ZenroEvent {
  const envelope = readExact(value, "event", ENVELOPE_KEYS);

  return {
    environment_id: readUuid(envelope, "environment_id"),
    journal_generation: envelope.uint("journal_generation"),
    seq: envelope.uint("seq"),
    conversation_id: readNullableUuid(envelope, "conversation_id"),
    run_id: readNullableUuid(envelope, "run_id"),
    command_id: readNullableUuid(envelope, "command_id"),
    at: envelope.str("at"),
    ...readBody(readTag(value, "event", "type"), envelope.raw("data")),
  };
}
