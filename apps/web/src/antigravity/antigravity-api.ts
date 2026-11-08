import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import { readAntigravity, type AntigravityView } from "../contract/agent/antigravity-contract.ts";

export type AntigravityApi = {
  getAntigravity(): Promise<ApiResult<AntigravityView>>;
  installAntigravity(): Promise<ApiResult<AntigravityView>>;
  signInAntigravity(): Promise<ApiResult<AntigravityView>>;
  /* the redirect URL copied from the browser */
  completeAntigravity(url: string): Promise<ApiResult<AntigravityView>>;
  /* stops a running install or sign-in */
  cancelAntigravity(): Promise<ApiResult<AntigravityView>>;
};

export function createHttpAntigravityApi(call: HttpCall): AntigravityApi {
  return {
    getAntigravity: () => call("GET", "/v1/antigravity", json(readAntigravity)),
    installAntigravity: () => call("POST", "/v1/antigravity/install", json(readAntigravity), {}),
    signInAntigravity: () => call("POST", "/v1/antigravity/sign-in", json(readAntigravity), {}),
    completeAntigravity: (url) =>
      call("POST", "/v1/antigravity/callback", json(readAntigravity), { url }),
    cancelAntigravity: () => call("DELETE", "/v1/antigravity/job", json(readAntigravity)),
  };
}
