/* renew this long before expiry */
export const RENEW_LEAD_MS = 120_000;

export type RenewPlan =
  | { kind: "idle" }
  | { kind: "wait"; ms: number }
  | { kind: "renew" }
  | { kind: "remint" };

/* hidden never renews; dead link remints */
export function planRenewal(nowMs: number, deadlineMs: number, visible: boolean): RenewPlan {
  if (!visible) {
    return { kind: "idle" };
  }

  if (nowMs >= deadlineMs) {
    return { kind: "remint" };
  }

  const untilRenew = deadlineMs - RENEW_LEAD_MS - nowMs;

  return untilRenew > 0 ? { kind: "wait", ms: untilRenew } : { kind: "renew" };
}
