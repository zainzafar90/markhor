import { describeFailure, type ApiResult } from "../api/zenro-api.ts";

export type ModelChange =
  | { kind: "idle" }
  | { kind: "saving"; model: string }
  | { kind: "failed"; message: string };

export const NO_CHANGE: ModelChange = { kind: "idle" };

export function shownModel(saved: string, change: ModelChange): string {
  return change.kind === "saving" ? change.model : saved;
}

/* sends carry what is shown; null: not loaded */
export function sendModel(saved: string | null, change: ModelChange): string | null {
  return saved === null ? null : shownModel(saved, change);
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
