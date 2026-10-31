import { json, projectPath, type HttpCall } from "../../api/http-call.ts";
import type { ApiResult } from "../../api/markhor-api.ts";
import {
  readPrDraftList,
  type PrDraftBody,
  type PrDraftKind,
  type PrDraftList,
} from "../../contract/git/pull-request-draft-contract.ts";
import {
  readPrWriteReply,
  type PrWriteReply,
  type PrWriteRequest,
} from "../../contract/git/pull-request-write-contract.ts";

/* a review is one host call with a 30 s step */
const WRITE_MS = 40_000;
const DRAFT_MS = 15_000;

export type PrDraftKey = { kind: PrDraftKind; thread_id: string | null };

export type PrWriteApi = {
  writePr(projectId: string, request: PrWriteRequest): Promise<ApiResult<PrWriteReply>>;
  getPrDrafts(projectId: string, number: number): Promise<ApiResult<PrDraftList>>;
  putPrDraft(
    projectId: string,
    number: number,
    draft: PrDraftBody,
  ): Promise<ApiResult<PrDraftList>>;
  discardPrDraft(
    projectId: string,
    number: number,
    key: PrDraftKey,
  ): Promise<ApiResult<PrDraftList>>;
};

function prPath(projectId: string, tail: string): string {
  return projectPath(projectId, `prs${tail}`);
}

export function createHttpPrWriteApi(call: HttpCall): PrWriteApi {
  return {
    writePr: (projectId, request) =>
      call("POST", prPath(projectId, "/write"), json(readPrWriteReply), request, WRITE_MS),
    getPrDrafts: (projectId, number) =>
      call(
        "GET",
        prPath(projectId, `/${number}/drafts`),
        json(readPrDraftList),
        undefined,
        DRAFT_MS,
      ),
    putPrDraft: (projectId, number, draft) =>
      call("PUT", prPath(projectId, `/${number}/drafts`), json(readPrDraftList), draft, DRAFT_MS),
    discardPrDraft: (projectId, number, key) =>
      call(
        "POST",
        prPath(projectId, `/${number}/drafts/discard`),
        json(readPrDraftList),
        key,
        DRAFT_MS,
      ),
  };
}
