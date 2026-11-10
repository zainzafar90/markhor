import { describeFailure } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { SettingField } from "./model-saver-list.ts";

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

const SUBJECT: Record<SettingField, string> = {
  default_model: "Model",
  permission_mode: "Mode",
  plan: "Plan mode",
  effort: "Effort",
  fast_mode: "Fast mode",
  thinking: "Thinking",
};

function failureCopy(result: Exclude<ApiResult<unknown>, { kind: "ok" }>, subject: string): string {
  if (result.kind === "unknown") {
    return `${subject} may not have changed. ${describeFailure(result)}`;
  }

  if (result.error.error === "persistence_failed") {
    return `${subject} may not have changed (${describeFailure(result)}). Try again.`;
  }

  if (result.error.error === "settings_conflict") {
    return `${subject} not changed: it was changed elsewhere first.`;
  }

  return `${subject} not changed: ${describeFailure(result)}`;
}

export function changeFailure(
  result: Exclude<ApiResult<unknown>, { kind: "ok" }>,
  field: SettingField = "default_model",
): ModelChange {
  return { kind: "failed", message: failureCopy(result, SUBJECT[field]) };
}
