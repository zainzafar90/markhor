import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import { readChecks, type PrChecks } from "../contract/pull-request-checks-contract.ts";
import {
  readPrDetail,
  readPrPatchReply,
  type PrDetail,
  type PrPatchReply,
} from "../contract/pull-request-detail-contract.ts";
import { readSection, type PrSection } from "../contract/pull-request-facts-contract.ts";
import { readPrList, type PrList } from "../contract/pull-request-list-contract.ts";

const DETAIL_MS = 25_000;

export type PrPatchRequest = { path: string; head: string };

export type PrApi = {
  getPrList(projectId: string, cursor: string | null, refresh: boolean): Promise<ApiResult<PrList>>;
  getPrDetail(projectId: string, number: number, refresh: boolean): Promise<ApiResult<PrDetail>>;
  getPrChecks(
    projectId: string,
    number: number,
    refresh: boolean,
  ): Promise<ApiResult<PrSection<PrChecks>>>;
  /* abortable when the file scrolls away */
  getPrPatch(
    projectId: string,
    number: number,
    request: PrPatchRequest,
    signal?: AbortSignal,
  ): Promise<ApiResult<PrPatchReply>>;
};

function prPath(projectId: string, tail: string, query: URLSearchParams): string {
  const text = query.size === 0 ? "" : `?${query}`;

  return `/v1/projects/${encodeURIComponent(projectId)}/prs${tail}${text}`;
}

function refreshQuery(refresh: boolean): URLSearchParams {
  return refresh ? new URLSearchParams({ refresh: "1" }) : new URLSearchParams();
}

const readChecksSection = (value: unknown): PrSection<PrChecks> =>
  readSection(value, "pr_checks", readChecks);

export function createHttpPrApi(call: HttpCall): PrApi {
  return {
    getPrList: (projectId, cursor, refresh) => {
      const query = refreshQuery(refresh);

      if (cursor !== null) {
        query.set("cursor", cursor);
      }

      return call("GET", prPath(projectId, "", query), json(readPrList), undefined, DETAIL_MS);
    },
    getPrDetail: (projectId, number, refresh) =>
      call(
        "GET",
        prPath(projectId, `/${number}`, refreshQuery(refresh)),
        json(readPrDetail),
        undefined,
        DETAIL_MS,
      ),
    getPrChecks: (projectId, number, refresh) =>
      call(
        "GET",
        prPath(projectId, `/${number}/checks`, refreshQuery(refresh)),
        json(readChecksSection),
        undefined,
        DETAIL_MS,
      ),
    getPrPatch: (projectId, number, request, signal) =>
      call(
        "GET",
        prPath(
          projectId,
          `/${number}/patch`,
          new URLSearchParams({ path: request.path, head: request.head }),
        ),
        json(readPrPatchReply),
        undefined,
        DETAIL_MS,
        signal,
      ),
  };
}
