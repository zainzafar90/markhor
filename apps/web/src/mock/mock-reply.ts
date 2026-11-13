import type { ErrorCode, ErrorReply } from "../contract/conversation/reply-contract.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { MockJournal } from "./mock-journal.ts";

export type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

export type RunAsync = <T>(
  run: () => ApiResult<T> | Promise<ApiResult<T>>,
) => Promise<ApiResult<T>>;

const STATUS: Record<ErrorCode, number> = {
  invalid: 400,
  unauthorized: 401,
  not_found: 404,
  command_id_conflict: 409,
  conversation_id_conflict: 409,
  group_id_conflict: 409,
  environment_mismatch: 409,
  run_mismatch: 409,
  approval_resolved: 409,
  question_answered: 409,
  unsupported: 422,
  rate_limited: 429,
  persistence_failed: 503,
  path_outside_home: 403,
  path_not_found: 404,
  path_exists: 409,
  not_a_git_repo: 422,
  project_id_conflict: 409,
  project_exists: 409,
  project_not_empty: 409,
  run_active: 409,
  no_changes: 409,
  push_rejected: 409,
  gh_missing: 422,
  gh_logged_out: 422,
  git_failed: 502,
  git_timeout: 504,
  git_auth_failed: 502,
  hook_failed: 422,
  git_identity_missing: 422,
  detached_head: 409,
  behind_upstream: 409,
  confirm_required: 409,
  git_busy: 409,
  settings_conflict: 409,
  checkpoint_unavailable: 409,
  rewind_stale: 409,
  pr_not_found: 404,
  pr_head_moved: 409,
  gh_rate_limited: 429,
  gh_timeout: 504,
  file_conflict: 409,
  terminal_off: 403,
  terminal_limit: 409,
  preview_off: 403,
  preview_limit: 409,
  peer_unreachable: 503,
  peer_rejected: 502,
  peer_no_reply: 504,
  switch_running: 409,
  switch_stale: 409,
  handoff_too_long: 422,
  file_too_large: 422,
  account_in_use: 409,
  account_exists: 409,
  chat_moving: 409,
  move_refused: 422,
  transfer_id_conflict: 409,
  hub_only: 403,
  owner_only: 403,
  last_owner: 409,
  clone_cancelled: 409,
  clone_auth_needed: 422,
};

export function rejection(
  journal: MockJournal,
  code: ErrorCode,
  message: string,
): ApiResult<never> {
  const error: ErrorReply = { environment_id: journal.environmentId, error: code, message };

  return {
    kind: "rejected",
    status: STATUS[code],
    error,
    retryAfterMs: code === "rate_limited" ? 1_000 : null,
  };
}

export function ok<T>(status: number, value: T): ApiResult<T> {
  return { kind: "ok", status, value };
}
