import type { ApiResult } from "../../api/api-result.ts";
import { describeServerFailure } from "../../api/markhor-api.ts";

export type StopState =
  | { kind: "idle" }
  | { kind: "asking" }
  /* sent; the sub-agent ends on its own report */
  | { kind: "sent" }
  /* 404: the run's control channel is gone */
  | { kind: "ended" }
  | { kind: "failed"; message: string };

export function stopStateOf(result: ApiResult<null>): StopState {
  if (result.kind === "ok") {
    return { kind: "sent" };
  }

  if (result.kind === "rejected" && result.status === 404) {
    return { kind: "ended" };
  }

  return { kind: "failed", message: describeServerFailure(result) };
}
