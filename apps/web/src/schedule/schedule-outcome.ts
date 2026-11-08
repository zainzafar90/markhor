import { describeFailure } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";

/* what a schedule write means for the screen */
export type ScheduleOutcome<T> =
  | { kind: "ok"; value: T }
  | { kind: "conflict"; message: string }
  | { kind: "stale"; message: string }
  | { kind: "invalid"; message: string }
  | { kind: "failed"; message: string };

const CONFLICT_TEXT = "This task was changed on another device. Showing the latest version.";
const STALE_TEXT = "That offer is out of date. The chat has moved on.";
const UNSENT_TEXT = "may not have reached the server. Try again; a retry will not duplicate it";

export function scheduleOutcome<T>(
  result: ApiResult<T>,
  onUnauthorized: () => void,
): ScheduleOutcome<T> {
  if (result.kind === "ok") {
    return { kind: "ok", value: result.value };
  }

  if (result.kind === "unknown") {
    return { kind: "failed", message: `No clear reply, so the change ${UNSENT_TEXT}.` };
  }

  if (result.status === 401) {
    onUnauthorized();
  }

  switch (result.error.error) {
    case "settings_conflict": {
      return { kind: "conflict", message: CONFLICT_TEXT };
    }
    case "run_mismatch": {
      return { kind: "stale", message: STALE_TEXT };
    }
    case "invalid": {
      return { kind: "invalid", message: result.error.message };
    }
    default: {
      return { kind: "failed", message: describeFailure(result) };
    }
  }
}
