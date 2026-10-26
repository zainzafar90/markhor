import type { ApiResult } from "../api/zenro-api.ts";
import type { PrChecks } from "../contract/pull-request-checks-contract.ts";
import type { PrDetail, PrPatchReply } from "../contract/pull-request-detail-contract.ts";
import type { PrSection } from "../contract/pull-request-facts-contract.ts";
import { PR_LIST_PAGE } from "../contract/pull-request-facts-contract.ts";
import type { PrList } from "../contract/pull-request-list-contract.ts";
import type { PrApi } from "../pull-requests/pr-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { filesOf, patchOf } from "./mock-pr-files.ts";
import { applyOverlay } from "./mock-pr-write-state.ts";
import { listRows, PENDING, REPO, sceneOf, type Scene } from "./mock-pr-scenes.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

const polls = new WeakMap<MockJournal, number>();

function pollsOf(journal: MockJournal): number {
  return polls.get(journal) ?? 0;
}

export function sceneFor(journal: MockJournal, number: number): Scene {
  return applyOverlay(journal, number, sceneOf(number, number === PENDING ? pollsOf(journal) : 0));
}

function detailOf(journal: MockJournal, number: number): PrDetail {
  const scene = sceneFor(journal, number);
  const files = filesOf(number);

  return {
    environment_id: journal.environmentId,
    header: scene.header,
    checks: { state: "ready", data: scene.checks },
    conversation: scene.conversation,
    files: {
      state: "ready",
      data: { head_sha: scene.header.head_sha, files: files.files, cut: files.cut },
    },
  };
}

function listOf(journal: MockJournal, projectId: string, cursor: string | null): PrList {
  const start = cursor === null ? 0 : Number(cursor);
  const rows = listRows().slice(start, start + PR_LIST_PAGE);

  return {
    environment_id: journal.environmentId,
    project_id: projectId,
    repo: REPO,
    rows,
    next_cursor: null,
  };
}

function patchReply(
  journal: MockJournal,
  number: number,
  path: string,
  head: string,
): ApiResult<PrPatchReply> {
  const live = sceneFor(journal, number).header.head_sha;

  if (live !== head) {
    return rejection(
      journal,
      "pr_head_moved",
      "The pull request has new commits since you looked.",
    );
  }

  return ok(200, {
    environment_id: journal.environmentId,
    repo: REPO,
    number,
    head_sha: head,
    path,
    patch: patchOf(path),
  });
}

export function mockPrApi(journal: MockJournal, read: Run): PrApi {
  return {
    getPrList: (projectId, cursor) => read(() => ok(200, listOf(journal, projectId, cursor))),
    getPrDetail: (_projectId, number) => read(() => ok(200, detailOf(journal, number))),
    getPrChecks: (_projectId, number) =>
      read(() => {
        const checks: PrChecks = sceneFor(journal, number).checks;
        const section: PrSection<PrChecks> = { state: "ready", data: checks };

        if (number === PENDING) {
          polls.set(journal, pollsOf(journal) + 1);
        }

        return ok(200, section);
      }),
    getPrPatch: (_projectId, number, request) =>
      read(() => patchReply(journal, number, request.path, request.head)),
  };
}
