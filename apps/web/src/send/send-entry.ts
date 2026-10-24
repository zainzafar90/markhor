import type { CommandStatus, SubmitCommand } from "../contract/command-contract.ts";
import type { ErrorCode } from "../contract/reply-contract.ts";
import type { SendDecision } from "./send-decision.ts";

export type SendState =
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

export type BrokenSend = { kind: "broken"; storageKey: string; raw: string; reason: string };

export type OutboxEntry = PendingSend | BrokenSend;

export function entryKey(entry: OutboxEntry): string {
  return entry.kind === "pending" ? entry.command.command_id : entry.storageKey;
}

export function isVisibleSend(entry: OutboxEntry): entry is PendingSend {
  return entry.kind === "pending" && entry.command.kind === "queue_next";
}

export function queueNextCommand(
  commandId: string,
  text: string,
  model: string | null,
  environmentId: string,
): SubmitCommand {
  return {
    command_id: commandId,
    kind: "queue_next",
    text,
    settings: { model },
    expected_run_id: null,
    expected_environment_id: environmentId,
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
