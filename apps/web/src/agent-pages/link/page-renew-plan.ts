import type { ApiResult } from "../../api/api-result.ts";
import { backoffDelayMs } from "../../api/retry-backoff.ts";

/* renew this long before expiry */
export const RENEW_LEAD_MS = 120_000;

export type RenewPlan =
  | { kind: "idle" }
  | { kind: "wait"; ms: number }
  | { kind: "renew" }
  | { kind: "remint" };

export type RenewClock = {
  nowMs: number;
  deadlineMs: number;
  visible: boolean;
  /* the server's 12 hour cap was reached */
  atCap: boolean;
};

/* a grant inside the lead means no more renewals */
export function grantHitCap(grantSecs: number): boolean {
  return grantSecs * 1_000 <= RENEW_LEAD_MS;
}

/* hidden never renews; capped waits; dead link remints */
export function planRenewal(clock: RenewClock): RenewPlan {
  if (!clock.visible) {
    return { kind: "idle" };
  }

  if (clock.nowMs >= clock.deadlineMs) {
    return { kind: "remint" };
  }

  if (clock.atCap) {
    return { kind: "wait", ms: clock.deadlineMs - clock.nowMs };
  }

  const untilRenew = clock.deadlineMs - RENEW_LEAD_MS - clock.nowMs;

  return untilRenew > 0 ? { kind: "wait", ms: untilRenew } : { kind: "renew" };
}

/* first wait after a refused mint */
const REMINT_BASE_MS = 15_000;

/* null: show the failure; a number: mint again then */
export function remintDelayMs<T>(result: ApiResult<T>, failures: number): number | null {
  if (result.kind !== "rejected" || result.error.error !== "rate_limited") {
    return null;
  }

  return result.retryAfterMs ?? backoffDelayMs(failures, REMINT_BASE_MS);
}
