import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readWarmChatsReply,
  type WarmChatsReply,
  type WarmChatsSettings,
} from "../contract/conversation/warm-chats-contract.ts";

const WARM_PATH = "/v1/settings/warm-chats";

export type WarmApi = {
  getWarmChats(): Promise<ApiResult<WarmChatsReply>>;
  setWarmChats(settings: WarmChatsSettings): Promise<ApiResult<WarmChatsReply>>;
};

export function createHttpWarmApi(call: HttpCall): WarmApi {
  return {
    getWarmChats: () => call("GET", WARM_PATH, json(readWarmChatsReply)),
    setWarmChats: (settings) => call("POST", WARM_PATH, json(readWarmChatsReply), settings),
  };
}
