import { failureMessage, type ApiResult } from "./markhor-api.ts";

type Unauthorized = { reportUnauthorized: () => void };

/* a failure throws; a 401 ends the session */
export async function apiValue<T>(session: Unauthorized, call: Promise<ApiResult<T>>): Promise<T> {
  const result = await call;

  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}
