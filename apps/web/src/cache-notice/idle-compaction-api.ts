import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  readIdleCompactionReply,
  type IdleCompactionMode,
  type IdleCompactionReply,
} from "../contract/cache/idle-compaction-contract.ts";

const PATH = "/v1/settings/idle-compaction";

export type IdleCompactionApi = {
  getIdleCompaction(): Promise<ApiResult<IdleCompactionReply>>;
  setIdleCompaction(mode: IdleCompactionMode): Promise<ApiResult<IdleCompactionReply>>;
};

export function createHttpIdleCompactionApi(call: HttpCall): IdleCompactionApi {
  return {
    getIdleCompaction: () => call("GET", PATH, json(readIdleCompactionReply)),
    setIdleCompaction: (mode) => call("POST", PATH, json(readIdleCompactionReply), { mode }),
  };
}
