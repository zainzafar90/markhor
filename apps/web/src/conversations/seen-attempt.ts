import { backoffDelayMs } from "../api/retry-backoff.ts";

/* flicking through chats marks nothing */
export const SEEN_DWELL_MS = 600;

export type SeenAttempt = { seq: number; status: "pending" | "saved" | "failed"; failures: number };

/* ms until the next seen write, or none */
export function seenDelay(attempt: SeenAttempt | null, target: number): number | null {
  if (attempt === null || attempt.seq !== target) {
    return SEEN_DWELL_MS;
  }

  return attempt.status === "failed" ? backoffDelayMs(attempt.failures) : null;
}

export function startAttempt(attempt: SeenAttempt | null, target: number): SeenAttempt {
  const failures = attempt?.seq === target ? attempt.failures : 0;

  return { seq: target, status: "pending", failures };
}

export function settleAttempt(
  attempt: SeenAttempt | null,
  target: number,
  saved: boolean,
): SeenAttempt | null {
  if (attempt === null || attempt.seq !== target) {
    return attempt;
  }

  if (saved) {
    return { ...attempt, status: "saved" };
  }

  return { ...attempt, status: "failed", failures: attempt.failures + 1 };
}
