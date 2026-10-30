import type { ApiResult } from "../api/markhor-api.ts";

export type PushOutcome =
  | { kind: "on"; subscriptionId: string }
  | { kind: "off" }
  | { kind: "blocked" }
  | { kind: "unknown"; message: string }
  | { kind: "failed"; message: string };

export const DELIVERY_UNCERTAIN = "Notification delivery is uncertain. Try turning it off again.";

export function failed(result: ApiResult<unknown>): PushOutcome {
  if (result.kind === "rejected") {
    return { kind: "failed", message: result.error.message };
  }

  return {
    kind: "failed",
    message: result.kind === "unknown" ? result.reason : "Unexpected reply.",
  };
}
