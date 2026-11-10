import type { ApiResult } from "../../api/api-result.ts";
import { json, type HttpCall } from "../../api/http-call.ts";
import {
  readPublishedTheme,
  type PublishedTheme,
  type SetPublishedTheme,
} from "./published-theme-contract.ts";

export type PublishedThemeApi = {
  getPublishedTheme(): Promise<ApiResult<PublishedTheme>>;
  /* owners only; null stops sharing */
  setPublishedTheme(body: SetPublishedTheme): Promise<ApiResult<PublishedTheme>>;
};

export function createHttpPublishedThemeApi(call: HttpCall): PublishedThemeApi {
  return {
    getPublishedTheme: () => call("GET", "/v1/themes/published", json(readPublishedTheme)),
    setPublishedTheme: (body) =>
      call("POST", "/v1/themes/published", json(readPublishedTheme), body),
  };
}
