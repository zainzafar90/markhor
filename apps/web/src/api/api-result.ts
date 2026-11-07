import type { ErrorReply } from "../contract/conversation/reply-contract.ts";

export type ApiResult<T> =
  | { kind: "ok"; status: number; value: T }
  | { kind: "rejected"; status: number; error: ErrorReply; retryAfterMs: number | null }
  /* reason is for logs only */
  | { kind: "unknown"; reason: string; unreadable?: true };
