import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { readAntigravity, type AntigravityView } from "../contract/agent/antigravity-contract.ts";

export type AntigravityApi = {
  getAntigravity(): Promise<ApiResult<AntigravityView>>;
  installAntigravity(): Promise<ApiResult<AntigravityView>>;
  signInAntigravity(): Promise<ApiResult<AntigravityView>>;
  /* stops a running install or sign-in */
  cancelAntigravity(): Promise<ApiResult<AntigravityView>>;
};

export function createHttpAntigravityApi(call: HttpCall): AntigravityApi {
  return {
    getAntigravity: () => call("GET", "/v1/antigravity", json(readAntigravity)),
    installAntigravity: () => call("POST", "/v1/antigravity/install", json(readAntigravity), {}),
    signInAntigravity: () => call("POST", "/v1/antigravity/sign-in", json(readAntigravity), {}),
    cancelAntigravity: () => call("DELETE", "/v1/antigravity/job", json(readAntigravity)),
  };
}
