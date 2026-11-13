import type { CommandStatus } from "../contract/run/command-contract.ts";
import type { AcceptedReply, ErrorCode } from "../contract/conversation/reply-contract.ts";
import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { ApiResult } from "../api/api-result.ts";

export type RefreshTarget = "none" | "conversation" | "conversations";

export type SendDecision =
  | { kind: "accepted"; status: CommandStatus }
  | { kind: "retry"; reason: string; delayMs: number; rateLimited: boolean }
  | { kind: "rejected"; code: ErrorCode; message: string; refresh: RefreshTarget }
  | { kind: "blocked"; code: "unauthorized" | "environment_mismatch"; message: string };

const REJECT_REFRESH: Partial<Record<ErrorCode, RefreshTarget>> = {
  run_mismatch: "conversation",
  not_found: "conversations",
};

/* the contract reply table, one row per branch */
export function decideSendReply(
  result: ApiResult<AcceptedReply>,
  attempt: number,
  commandId: string,
): SendDecision {
  if (result.kind === "ok" && result.value.receipt.command_id === commandId) {
    return { kind: "accepted", status: result.value.status };
  }

  if (result.kind === "ok") {
    const reason = "receipt names a different command";
    return { kind: "retry", reason, delayMs: backoffDelayMs(attempt), rateLimited: false };
  }

  if (result.kind === "unknown") {
    return {
      kind: "retry",
      reason: result.reason,
      delayMs: backoffDelayMs(attempt),
      rateLimited: false,
    };
  }

  const { error, message } = result.error;

  switch (error) {
    case "persistence_failed":
    case "peer_unreachable":
    case "peer_rejected":
    case "peer_no_reply": {
      return {
        kind: "retry",
        reason: message,
        delayMs: backoffDelayMs(attempt),
        rateLimited: false,
      };
    }
    case "rate_limited": {
      const delayMs = result.retryAfterMs ?? backoffDelayMs(attempt);
      return { kind: "retry", reason: message, delayMs, rateLimited: true };
    }
    case "unauthorized":
    case "environment_mismatch": {
      return { kind: "blocked", code: error, message };
    }
    case "command_id_conflict":
    case "conversation_id_conflict":
    case "group_id_conflict":
    case "run_mismatch":
    case "approval_resolved":
    case "question_answered":
    case "unsupported":
    case "invalid":
    case "not_found":
    case "path_outside_home":
    case "path_not_found":
    case "path_exists":
    case "not_a_git_repo":
    case "project_id_conflict":
    case "project_exists":
    case "project_not_empty":
    case "run_active":
    case "no_changes":
    case "push_rejected":
    case "settings_conflict":
    case "checkpoint_unavailable":
    case "rewind_stale":
    case "pr_not_found":
    case "pr_head_moved":
    case "gh_rate_limited":
    case "gh_timeout":
    case "file_conflict":
    case "terminal_off":
    case "terminal_limit":
    case "preview_off":
    case "preview_limit":
    case "gh_missing":
    case "gh_logged_out":
    case "git_failed":
    case "git_timeout":
    case "git_auth_failed":
    case "hook_failed":
    case "git_identity_missing":
    case "detached_head":
    case "behind_upstream":
    case "confirm_required":
    case "git_busy":
    case "switch_running":
    case "switch_stale":
    case "account_in_use":
    case "account_exists":
    case "handoff_too_long":
    case "chat_moving":
    case "move_refused":
    case "transfer_id_conflict":
    case "hub_only":
    case "owner_only":
    case "file_too_large":
    case "clone_cancelled":
    case "clone_auth_needed":
    case "last_owner": {
      return { kind: "rejected", code: error, message, refresh: REJECT_REFRESH[error] ?? "none" };
    }
  }
}
