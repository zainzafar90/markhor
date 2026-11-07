import { failureMessage } from "./markhor-api.ts";
import type { ApiResult } from "./api-result.ts";

type Unauthorized = { reportUnauthorized: () => void };

/* a failure throws; a 401 ends the session */
export async function apiValue<T>(session: Unauthorized, call: Promise<ApiResult<T>>): Promise<T> {
  const result = await call;

  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}
