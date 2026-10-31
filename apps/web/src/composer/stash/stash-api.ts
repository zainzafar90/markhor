import { json, type HttpCall } from "../../api/http-call.ts";
import type { ApiResult } from "../../api/markhor-api.ts";
import {
  readStashList,
  readStashSaved,
  readStashTaken,
  type SaveStash,
  type StashList,
  type StashSaved,
  type StashTaken,
} from "../../contract/conversation/draft-stash-contract.ts";

export type StashApi = {
  listStash(): Promise<ApiResult<StashList>>;
  saveStash(body: SaveStash, expectedDrop?: string | null): Promise<ApiResult<StashSaved>>;
  takeStash(stashId: string, requestId: string): Promise<ApiResult<StashTaken>>;
  acknowledgeStash(stashId: string, requestId: string): Promise<ApiResult<StashList>>;
  removeStash(stashId: string): Promise<ApiResult<StashList>>;
};

function entry(stashId: string, action: string): string {
  return `/v1/stash/${encodeURIComponent(stashId)}/${action}`;
}

export function createHttpStashApi(call: HttpCall): StashApi {
  return {
    listStash: () => call("GET", "/v1/stash", json(readStashList)),
    saveStash: (body, expectedDrop = null) => {
      const path =
        expectedDrop === null
          ? "/v1/stash"
          : `/v1/stash?expected_drop=${encodeURIComponent(expectedDrop)}`;

      return call("POST", path, json(readStashSaved), body);
    },
    takeStash: (stashId, requestId) =>
      call("POST", entry(stashId, "take"), json(readStashTaken), { request_id: requestId }),
    acknowledgeStash: (stashId, requestId) =>
      call("POST", entry(stashId, "ack"), json(readStashList), { request_id: requestId }),
    removeStash: (stashId) => call("POST", entry(stashId, "remove"), json(readStashList), {}),
  };
}
