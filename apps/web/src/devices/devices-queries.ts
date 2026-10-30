import type { ApiResult } from "../api/markhor-api.ts";
import { describeFailure } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { DeviceList } from "../contract/device-contract.ts";
import { devicesKey } from "../environments/env-query-keys.ts";

/* last seen moves without any event */
const DEVICES_REFRESH_MS = 30_000;

/* a refused change reads in the server's own words */
export function deviceFailure(
  result: Exclude<ApiResult<unknown>, { kind: "ok" }>,
  onUnauthorized: () => void,
): string {
  if (result.kind === "rejected" && result.status === 401) {
    onUnauthorized();
  }

  if (result.kind === "rejected") {
    return result.error.message;
  }

  return `Not confirmed: ${describeFailure(result)}. Refresh to check.`;
}

export async function deviceValue<T>(session: AppSession, call: Promise<ApiResult<T>>): Promise<T> {
  const result = await call;

  if (result.kind !== "ok") {
    throw new Error(deviceFailure(result, session.reportUnauthorized));
  }

  return result.value;
}

export function devicesQuery(session: AppSession) {
  return {
    queryKey: devicesKey(session.environment.key),
    queryFn: (): Promise<DeviceList> => deviceValue(session, session.api.getDevices()),
    staleTime: DEVICES_REFRESH_MS,
    refetchInterval: DEVICES_REFRESH_MS,
  };
}
