import type {
  ApprovalReply,
  Decision,
  ResolvedApprovalStatus,
} from "../contract/run/approval-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { MarkhorApi } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";

export type DecisionOutcome =
  | { kind: "decided"; status: ResolvedApprovalStatus }
  | { kind: "conflict" }
  | { kind: "failed"; code: ErrorCode | null; message: string };

type DecisionStep = DecisionOutcome | { kind: "retry"; reason: string; delayMs: number };

export type DecisionOptions = {
  api: Pick<MarkhorApi, "decideApproval">;
  sleep(ms: number): Promise<void>;
  maxAttempts?: number;
};

const MAX_ATTEMPTS = 5;

/* replaying the same decision is safe: 200 */
function decideApprovalReply(result: ApiResult<ApprovalReply>, attempt: number): DecisionStep {
  if (result.kind === "ok") {
    return { kind: "decided", status: result.value.status };
  }

  if (result.kind === "unknown") {
    return { kind: "retry", reason: result.reason, delayMs: backoffDelayMs(attempt) };
  }

  const { error, message } = result.error;

  if (error === "approval_resolved") {
    return { kind: "conflict" };
  }

  if (error === "rate_limited") {
    return {
      kind: "retry",
      reason: message,
      delayMs: result.retryAfterMs ?? backoffDelayMs(attempt),
    };
  }

  if (result.status >= 500) {
    return { kind: "retry", reason: message, delayMs: backoffDelayMs(attempt) };
  }

  return { kind: "failed", code: error, message };
}

export async function sendApprovalDecision(
  options: DecisionOptions,
  approvalId: string,
  decision: Decision,
): Promise<DecisionOutcome> {
  const maxAttempts = options.maxAttempts ?? MAX_ATTEMPTS;
  let reason = "no attempt made";

  for (let attempt = 0; attempt < maxAttempts; attempt += 1) {
    const result = await options.api.decideApproval(approvalId, { decision });
    const step = decideApprovalReply(result, attempt);

    if (step.kind !== "retry") {
      return step;
    }

    reason = step.reason;
    console.warn("markhor: approval decision retry", { approvalId, attempt, reason });

    if (attempt + 1 < maxAttempts) {
      await options.sleep(step.delayMs);
    }
  }

  return { kind: "failed", code: null, message: reason };
}
