import { describeFailure } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";

type SwitchFailure = {
  message: string;
  refresh: boolean;
};

export function switchFailure(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): SwitchFailure {
  if (result.kind === "rejected") {
    if (result.error.error === "invalid") {
      return { message: result.error.message, refresh: false };
    }

    const moved = result.error.error === "switch_stale" || result.error.error === "switch_running";

    if (moved) {
      return { message: result.error.message, refresh: true };
    }
  }

  return { message: describeFailure(result), refresh: false };
}
