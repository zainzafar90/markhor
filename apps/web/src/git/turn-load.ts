import type { ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";

/* a typed refusal stays data, not a thrown error */
export type Failed<T> = { kind: "failed"; result: Exclude<ApiResult<T>, { kind: "ok" }> };

export function refused<T>(
  session: Pick<AppSession, "reportUnauthorized">,
  result: Exclude<ApiResult<T>, { kind: "ok" }>,
): Failed<T> {
  if (result.kind === "rejected" && result.status === 401) {
    session.reportUnauthorized();
  }

  return { kind: "failed", result };
}
