import { json, type HttpCall } from "../../api/http-call.ts";
import type { ApiResult } from "../../api/zenro-api.ts";
import {
  readStashList,
  readStashSaved,
  readStashTaken,
  type SaveStash,
  type StashList,
  type StashSaved,
  type StashTaken,
} from "../../contract/draft-stash-contract.ts";

export type StashApi = {
  listStash(): Promise<ApiResult<StashList>>;
  saveStash(body: SaveStash): Promise<ApiResult<StashSaved>>;
  takeStash(stashId: string): Promise<ApiResult<StashTaken>>;
  removeStash(stashId: string): Promise<ApiResult<StashList>>;
};

function entry(stashId: string, action: string): string {
  return `/v1/stash/${encodeURIComponent(stashId)}/${action}`;
}

export function createHttpStashApi(call: HttpCall): StashApi {
  return {
    listStash: () => call("GET", "/v1/stash", json(readStashList)),
    saveStash: (body) => call("POST", "/v1/stash", json(readStashSaved), body),
    takeStash: (stashId) => call("POST", entry(stashId, "take"), json(readStashTaken), {}),
    removeStash: (stashId) => call("POST", entry(stashId, "remove"), json(readStashList), {}),
  };
}
