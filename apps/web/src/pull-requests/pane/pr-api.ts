import { json, projectPath, queryString, type HttpCall } from "../../api/http-call.ts";
import type { ApiResult } from "../../api/api-result.ts";
import { readChecks, type PrChecks } from "../../contract/git/pull-request-checks-contract.ts";
import {
  readPrDetail,
  readPrPatchReply,
  type PrDetail,
  type PrPatchReply,
} from "../../contract/git/pull-request-detail-contract.ts";
import { readSection, type PrSection } from "../../contract/git/pull-request-facts-contract.ts";
import {
  readPrList,
  type PrList,
  type PrListFilter,
} from "../../contract/git/pull-request-list-contract.ts";
import {
  readPrTeamList,
  type PrTeamList,
} from "../../contract/git/team/pull-request-team-contract.ts";
import { filterQuery } from "./filter/pr-filter-model.ts";

const DETAIL_MS = 25_000;

type PrPatchRequest = { path: string; head: string };

export type PrApi = {
  getPrList(
    projectId: string,
    cursor: string | null,
    refresh: boolean,
    filter: PrListFilter,
  ): Promise<ApiResult<PrList>>;
  getPrDetail(projectId: string, number: number, refresh: boolean): Promise<ApiResult<PrDetail>>;
  getPrChecks(
    projectId: string,
    number: number,
    refresh: boolean,
  ): Promise<ApiResult<PrSection<PrChecks>>>;
  /* once per picker open; no polling */
  getPrTeams(projectId: string): Promise<ApiResult<PrTeamList>>;
  /* abortable when the file scrolls away */
  getPrPatch(
    projectId: string,
    number: number,
    request: PrPatchRequest,
    signal?: AbortSignal,
  ): Promise<ApiResult<PrPatchReply>>;
};

function prPath(projectId: string, tail: string, query: string): string {
  return `${projectPath(projectId, `prs${tail}`)}${query}`;
}

function refreshQuery(refresh: boolean): string {
  return queryString({ refresh: refresh ? "1" : null });
}

const readChecksSection = (value: unknown): PrSection<PrChecks> =>
  readSection(value, "pr_checks", readChecks);

export function createHttpPrApi(call: HttpCall): PrApi {
  return {
    getPrList: (projectId, cursor, refresh, filter) => {
      const query = queryString({
        refresh: refresh ? "1" : null,
        cursor,
        ...filterQuery(filter),
      });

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
    getPrTeams: (projectId) =>
      call("GET", projectPath(projectId, "pr-teams"), json(readPrTeamList), undefined, DETAIL_MS),
    getPrPatch: (projectId, number, request, signal) =>
      call(
        "GET",
        prPath(
          projectId,
          `/${number}/patch`,
          queryString({ path: request.path, head: request.head }),
        ),
        json(readPrPatchReply),
        undefined,
        DETAIL_MS,
        signal,
      ),
  };
}
