import { describeFailure, type ApiResult } from "../api/zenro-api.ts";

export type ModelChange =
  | { kind: "idle" }
  | { kind: "saving"; model: string }
  | { kind: "failed"; message: string };

export const NO_CHANGE: ModelChange = { kind: "idle" };

/* optimistic: the pick shows before the server answers */
export function shownModel(saved: string, change: ModelChange): string {
  return change.kind === "saving" ? change.model : saved;
}

/* a send racing the save still uses the pick */
export function sendModel(change: ModelChange): string | null {
  return change.kind === "saving" ? change.model : null;
}

export function changeFailure(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): ModelChange {
  const reason = describeFailure(result);

  return {
    kind: "failed",
    message:
      result.kind === "unknown"
        ? `Model may not have changed (${reason}). Try again.`
        : `Model not changed: ${reason}`,
  };
}
