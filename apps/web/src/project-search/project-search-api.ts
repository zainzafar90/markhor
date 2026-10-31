import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readProjectSearchResults,
  readProjectSearchWarm,
  type ProjectSearchResults,
  type ProjectSearchWarm,
} from "../contract/workspace/project-search-contract.ts";
import { searchParams, type ParsedQuery } from "./project-search-queries.ts";

export type ProjectSearchApi = {
  searchProject(
    conversationId: string,
    query: ParsedQuery,
    signal?: AbortSignal,
  ): Promise<ApiResult<ProjectSearchResults>>;
  /* starts the folder's search index; the reply never waits for it */
  warmProjectSearch(conversationId: string): Promise<ApiResult<ProjectSearchWarm>>;
};

export function createHttpProjectSearchApi(call: HttpCall): ProjectSearchApi {
  return {
    searchProject: (conversationId, query, signal) =>
      call(
        "GET",
        chatPath(conversationId, `project-search?${searchParams(query)}`),
        json(readProjectSearchResults),
        undefined,
        undefined,
        signal,
      ),
    warmProjectSearch: (conversationId) =>
      call(
        "POST",
        chatPath(conversationId, "project-search/warm"),
        json(readProjectSearchWarm),
        {},
      ),
  };
}
