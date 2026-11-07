import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { readUpdateStatus, type UpdateStatus } from "../contract/workspace/update-contract.ts";

/* every call answers with the current status */
export type UpdateApi = {
  getUpdate(): Promise<ApiResult<UpdateStatus>>;
  checkUpdate(): Promise<ApiResult<UpdateStatus>>;
  installUpdate(): Promise<ApiResult<UpdateStatus>>;
};

/* server retries GitHub for up to 70 s */
const CHECK_TIMEOUT_MS = 90_000;

export function createHttpUpdateApi(call: HttpCall): UpdateApi {
  const status = json(readUpdateStatus);

  return {
    getUpdate: () => call("GET", "/v1/update", status),
    checkUpdate: () => call("POST", "/v1/update/check", status, {}, CHECK_TIMEOUT_MS),
    installUpdate: () => call("POST", "/v1/update/install", status, {}),
  };
}
