import type { AttentionKind } from "../contract/conversation-contract.ts";
import type { RowStatus } from "../conversations/sidebar-rows.ts";

export type ChatStatus =
  | "queued"
  | "working"
  | "needs_you"
  | "done"
  | "failed"
  | "stopped"
  | "idle";

export type RunOutcome = "completed" | "failed" | "interrupted";

export type StatusInput = {
  status: RowStatus;
  attention: AttentionKind | null;
  unread: boolean;
  /* the client keeps no per-chat run outcome yet */
  outcome?: RunOutcome | null;
};

function finishedStatus(outcome: RunOutcome | null | undefined): ChatStatus {
  if (outcome === "failed") {
    return "failed";
  }

  return outcome === "interrupted" ? "stopped" : "done";
}

export function chatStatus(input: StatusInput): ChatStatus {
  switch (input.status) {
    case "running": {
      return "working";
    }
    case "queued":
    case "creating": {
      return "queued";
    }
    case "needs_attention": {
      return "needs_you";
    }
    case "failed": {
      return "failed";
    }
    case "paused": {
      return "stopped";
    }
    case "idle": {
      if (input.attention !== null) {
        return "needs_you";
      }

      return input.unread ? finishedStatus(input.outcome) : "idle";
    }
  }
}

export const STATUS_WORD: Record<ChatStatus, string> = {
  queued: "Queued",
  working: "Working",
  needs_you: "Needs you",
  done: "Done",
  failed: "Failed",
  stopped: "Stopped",
  idle: "Idle",
};
