import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import {
  readProjectSearchResults,
  readProjectSearchWarm,
  type ProjectSearchResults,
  type ProjectSearchWarm,
} from "../contract/project-search-contract.ts";
import { searchParams, type ParsedQuery } from "./project-search-query.ts";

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
        `/v1/conversations/${encodeURIComponent(conversationId)}/project-search?${searchParams(query)}`,
        json(readProjectSearchResults),
        undefined,
        undefined,
        signal,
      ),
    warmProjectSearch: (conversationId) =>
      call(
        "POST",
        `/v1/conversations/${encodeURIComponent(conversationId)}/project-search/warm`,
        json(readProjectSearchWarm),
        {},
      ),
  };
}
