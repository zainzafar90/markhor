import {
  readApprovalRequested,
  readApprovalResolved,
  type ApprovalRequested,
  type ApprovalResolved,
} from "./approval-contract.ts";
import { readBookmarkedEvent, type BookmarkChange } from "../conversation/bookmark-contract.ts";
import { readCheckpointCaptured, type CheckpointFacts } from "../transfer/checkpoint-contract.ts";
import { readAcceptedCommand, type AcceptedCommand } from "./command-contract.ts";
import { readContextEvent, type ContextEventBody } from "../conversation/context-contract.ts";
import { readExact, UnknownTag, readNullableUuid, readTag, readUuid } from "../contract-reader.ts";
import {
  readConversationEvent,
  type ConversationEventBody,
} from "../conversation/conversation-event-contract.ts";
import type { HandoffEventBody } from "../transfer/handoff-event-contract.ts";
import type { CommandsChangedEventBody } from "../agent/agent-commands-contract.ts";
import { readMcpServer, type McpEventBody } from "../agent/mcp-server-contract.ts";
import { readFeatureEvent } from "./event-feature-contract.ts";
import type { ImportEventBody } from "../transfer/import-event-contract.ts";
import { readQuestionEvent, type QuestionEventBody } from "./question-contract.ts";
import type { RewindEventBody } from "../transfer/rewind-event-contract.ts";
import type { AccountEventBody } from "../agent/account-contract.ts";
import type { ScheduleEventBody } from "../schedule/schedule-event-contract.ts";
import { readQueueEvent, type QueueEventBody } from "./queue-edit-contract.ts";
import type { TransferEventBody } from "../transfer/transfer-event-contract.ts";
import type { WaveFourEventBody } from "../git/pull-request-event-contract.ts";
import { readReconciled, type Reconciled } from "../conversation/reconcile-contract.ts";
import { readRunBasicEvent, type RunBasicEventBody } from "./run-basic-event-contract.ts";
import { readRunEndEvent, type RunEndEventBody } from "./run-end-contract.ts";
import { readSteerEvent, type SteerEventBody } from "./steer-event-contract.ts";
import { readToolEvent, type ToolEventBody } from "./tool-event-contract.ts";
import { readUsage, type Usage } from "../agent/usage-contract.ts";
import { readUsageLimits, type UsageLimits } from "../agent/usage-limits-contract.ts";
import {
  readWorkspaceEvent,
  workspaceEventType,
  type WorkspaceEventBody,
} from "../workspace/workspace-event-contract.ts";

export type EventBody =
  | ConversationEventBody
  | { type: "message.bookmarked"; data: BookmarkChange }
  | { type: "checkpoint.captured"; data: CheckpointFacts }
  | { type: "command.accepted"; data: AcceptedCommand }
  | RunBasicEventBody
  | SteerEventBody
  | ToolEventBody
  | ImportEventBody
  | { type: "run.usage"; data: Usage }
  | ContextEventBody
  | McpEventBody
  | CommandsChangedEventBody
  | { type: "usage.limits_observed"; data: UsageLimits }
  | RunEndEventBody
  | { type: "run.reconciled"; data: Reconciled }
  | { type: "run.approval_requested"; data: ApprovalRequested }
  | { type: "run.approval_resolved"; data: ApprovalResolved }
  | QuestionEventBody
  | QueueEventBody
  | RewindEventBody
  | HandoffEventBody
  | TransferEventBody
  | WaveFourEventBody
  | ScheduleEventBody
  | AccountEventBody
  | WorkspaceEventBody;

export type MarkhorEvent = {
  environment_id: string;
  journal_generation: number;
  seq: number;
  /* null for project.*, schedule.*, accounts.* and usage.limits_observed */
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

  switch (type) {
    case "conversation.created":
    case "conversation.titled":
    case "conversation.marked":
    case "conversation.settings_changed":
    case "conversation.parked_reply":
    case "conversation.parked_tool": {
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
    case "command.requeued":
    case "command.promoted":
    case "run.steer_delivered": {
      return readSteerEvent(type, value, path);
    }
    case "command.resolved":
    case "queue.paused":
    case "queue.resumed":
    case "run.dispatch_unknown":
    case "run.started":
    case "run.text":
    case "run.reasoning": {
      return readRunBasicEvent(type, value, path);
    }
    case "run.tool_call":
    case "run.tool_result": {
      return readToolEvent(type, value, path);
    }
    case "run.usage": {
      return { type, data: readUsage(value, path) };
    }
    case "run.context":
    case "run.compacting":
    case "run.compacted": {
      return readContextEvent(type, value, path);
    }
    case "run.mcp_server": {
      return { type, data: readMcpServer(value, path) };
    }
    case "run.commands_changed": {
      readExact(value, path, []);

      return { type, data: {} };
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
      const feature = readFeatureEvent(type, value, path);

      if (feature !== undefined) {
        return feature;
      }

      const workspace = workspaceEventType(type);

      if (workspace === undefined) {
        throw new UnknownTag(`event.type: unknown event type "${type}"`, type);
      }

      return readWorkspaceEvent(workspace, value, path);
    }
  }
}

export function readEvent(value: unknown): MarkhorEvent {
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
