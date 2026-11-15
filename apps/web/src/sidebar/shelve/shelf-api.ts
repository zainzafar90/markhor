import { json, type HttpCall } from "../../api/http-call.ts";
import type { ApiResult } from "../../api/api-result.ts";
import {
  readShelfReply,
  type ShelfReply,
  type ShelfSetting,
} from "../../contract/cache/shelf-contract.ts";

const PATH = "/v1/settings/shelf";

export type ShelfApi = {
  getShelf(): Promise<ApiResult<ShelfReply>>;
  setShelf(setting: ShelfSetting): Promise<ApiResult<ShelfReply>>;
};

export function createHttpShelfApi(call: HttpCall): ShelfApi {
  return {
    getShelf: () => call("GET", PATH, json(readShelfReply)),
    setShelf: (setting) => call("POST", PATH, json(readShelfReply), setting),
  };
}
