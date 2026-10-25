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

function failureCopy(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): string {
  if (result.kind === "unknown" || result.error.error === "persistence_failed") {
    return `Model may not have changed (${describeFailure(result)}). Try again.`;
  }

  if (result.error.error === "settings_conflict") {
    return "Model not changed: it was changed elsewhere first.";
  }

  return `Model not changed: ${describeFailure(result)}`;
}

export function changeFailure(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): ModelChange {
  return { kind: "failed", message: failureCopy(result) };
}
