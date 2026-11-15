import type { CommandStatus, SubmitCommand } from "../contract/run/command-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import type { SendDecision } from "./send-decision.ts";
import type { SendRecord } from "./send-record.ts";

export type SendState =
  | { kind: "uploading" }
  | { kind: "upload_lost"; ids: string[] }
  | { kind: "sending"; attempt: number }
  | { kind: "unconfirmed"; attempt: number; retryAt: number; reason: string; rateLimited: boolean }
  | { kind: "accepted"; status: CommandStatus }
  | { kind: "rejected"; code: ErrorCode; message: string }
  | { kind: "blocked"; code: "unauthorized" | "environment_mismatch"; message: string };

export type PendingSend = {
  kind: "pending";
  conversationId: string;
  environmentId: string;
  storageKey: string | null;
  command: SubmitCommand;
  state: SendState;
};

export function sendNeedsEdit(state: SendState): boolean {
  return state.kind === "rejected" && state.code === "handoff_too_long";
}

export type BrokenSend = { kind: "broken"; storageKey: string; raw: string; reason: string };

export type OutboxEntry = PendingSend | BrokenSend;

export function isVisibleSend(entry: OutboxEntry): entry is PendingSend {
  return entry.kind === "pending" && entry.command.kind === "queue_next";
}

export type SendExtras = {
  attachments: string[];
  images_as_files: boolean;
  skip_idle_compaction?: boolean;
  retry_of?: string;
};

export const NO_EXTRAS: SendExtras = { attachments: [], images_as_files: false };

/* fields omitted when empty, as on server */
export function queueNextCommand(
  commandId: string,
  text: string,
  model: string | null,
  environmentId: string,
  extras: SendExtras = NO_EXTRAS,
): SubmitCommand {
  return {
    command_id: commandId,
    kind: "queue_next",
    text,
    settings: { model },
    expected_run_id: null,
    expected_environment_id: environmentId,
    ...(extras.attachments.length > 0 && { attachments: extras.attachments }),
    ...(extras.images_as_files && { images_as_files: true }),
    ...(extras.skip_idle_compaction && { skip_idle_compaction: true }),
    ...(extras.retry_of !== undefined && { retry_of: extras.retry_of }),
  };
}

export function recordCommand(record: SendRecord, environmentId: string): SubmitCommand {
  return queueNextCommand(record.command_id, record.text, record.model, environmentId, record);
}

export function commandExtras(command: SubmitCommand): SendExtras {
  return {
    attachments: command.attachments ?? [],
    images_as_files: command.images_as_files ?? false,
    ...(command.skip_idle_compaction && { skip_idle_compaction: true }),
    ...(command.retry_of !== undefined && { retry_of: command.retry_of }),
  };
}

export function interruptCommand(
  commandId: string,
  runId: string,
  environmentId: string,
): SubmitCommand {
  return {
    command_id: commandId,
    kind: "interrupt",
    text: "",
    settings: { model: null },
    expected_run_id: runId,
    expected_environment_id: environmentId,
  };
}

export function pendingSend(
  conversationId: string,
  environmentId: string,
  storageKey: string | null,
  command: SubmitCommand,
): PendingSend {
  return {
    kind: "pending",
    conversationId,
    environmentId,
    storageKey,
    command,
    state: { kind: "sending", attempt: 0 },
  };
}

export function stateAfter(decision: SendDecision, attempt: number, now: number): SendState {
  switch (decision.kind) {
    case "accepted": {
      return { kind: "accepted", status: decision.status };
    }
    case "retry": {
      return {
        kind: "unconfirmed",
        attempt,
        retryAt: now + decision.delayMs,
        reason: decision.reason,
        rateLimited: decision.rateLimited,
      };
    }
    case "rejected": {
      return { kind: "rejected", code: decision.code, message: decision.message };
    }
    case "blocked": {
      return { kind: "blocked", code: decision.code, message: decision.message };
    }
  }
}

export type SendAgainResult = { kind: "sent" } | { kind: "failed"; message: string };

export const NOT_SAVED =
  "Not sent: this browser could not save the message first. The original is kept.";
