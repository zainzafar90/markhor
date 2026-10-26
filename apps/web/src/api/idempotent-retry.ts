import type { Failure } from "../errors/workspace-error-copy.ts";
import { backoffDelayMs } from "./retry-backoff.ts";
import type { ApiResult } from "./zenro-api.ts";

export type RetryOutcome<T> =
  | { kind: "ok"; value: T }
  | { kind: "unauthorized" }
  | { kind: "failed"; failure: Failure }
  | { kind: "exhausted"; last: Failure };

export type Sleep = (ms: number) => Promise<void>;

const MAX_ATTEMPTS = 8;

const RETRYABLE = ["persistence_failed", "rate_limited"];

export const timerSleep: Sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/* the outcome may have landed, so the same request can repeat */
export function isUnknownOutcome(result: Failure): boolean {
  return result.kind === "unknown" || RETRYABLE.includes(result.error.error);
}

/* only for writes the server dedupes by id */
export async function retryIdempotent<T>(
  send: () => Promise<ApiResult<T>>,
  sleep: Sleep = timerSleep,
): Promise<RetryOutcome<T>> {
  let last: Failure = { kind: "unknown", reason: "no attempt was made" };

  for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt += 1) {
    const result = await send();

    if (result.kind === "ok") {
      return { kind: "ok", value: result.value };
    }

    last = result;

    if (result.kind === "rejected" && result.status === 401) {
      return { kind: "unauthorized" };
    }

    if (!isUnknownOutcome(result)) {
      return { kind: "failed", failure: result };
    }

    const retryAfter = result.kind === "rejected" ? result.retryAfterMs : null;

    await sleep(retryAfter ?? backoffDelayMs(attempt));
  }

  return { kind: "exhausted", last };
}
