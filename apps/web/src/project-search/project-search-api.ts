import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import {
  readProjectSearchResults,
  type ProjectSearchResults,
} from "../contract/project-search-contract.ts";
import { searchParams, type ParsedQuery } from "./project-search-query.ts";

export type ProjectSearchApi = {
  searchProject(
    conversationId: string,
    query: ParsedQuery,
    signal?: AbortSignal,
  ): Promise<ApiResult<ProjectSearchResults>>;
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
  };
}
