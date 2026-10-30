import type { ApiResult } from "../api/markhor-api.ts";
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

/* wraps an ok value; a refusal stays data via refused */
export function settled<T, Ok extends { kind: "ok" }>(
  session: Pick<AppSession, "reportUnauthorized">,
  result: ApiResult<T>,
  wrap: (value: T) => Ok,
): Ok | Failed<T> {
  return result.kind === "ok" ? wrap(result.value) : refused(session, result);
}
