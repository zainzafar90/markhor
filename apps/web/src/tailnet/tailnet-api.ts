import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import { readTailnetHttps, type TailnetHttps } from "./tailnet-contract.ts";

export type TailnetApi = {
  getTailnetHttps(): Promise<ApiResult<TailnetHttps>>;
  turnOnTailnetHttps(): Promise<ApiResult<TailnetHttps>>;
  turnOffTailnetHttps(): Promise<ApiResult<TailnetHttps>>;
};

/* server allows 15 s for a change */
const CHANGE_TIMEOUT_MS = 30_000;

export function createHttpTailnetApi(call: HttpCall): TailnetApi {
  const state = json(readTailnetHttps);

  return {
    getTailnetHttps: () => call("GET", "/v1/tailnet/https", state),
    turnOnTailnetHttps: () => call("POST", "/v1/tailnet/https/on", state, {}, CHANGE_TIMEOUT_MS),
    turnOffTailnetHttps: () => call("POST", "/v1/tailnet/https/off", state, {}, CHANGE_TIMEOUT_MS),
  };
}
