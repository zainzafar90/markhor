import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { DeviceList } from "../contract/workspace/device-contract.ts";
import { devicesKey } from "../environments/env-query-keys.ts";

/* last seen moves without any event */
const DEVICES_REFRESH_MS = 30_000;

export function devicesQuery(session: AppSession) {
  return {
    queryKey: devicesKey(session.environment.key),
    queryFn: (): Promise<DeviceList> => apiValue(session, session.api.getDevices()),
    staleTime: DEVICES_REFRESH_MS,
    refetchInterval: DEVICES_REFRESH_MS,
  };
}
