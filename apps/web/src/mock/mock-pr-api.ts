import type { ApiResult } from "../api/api-result.ts";
import type { PrChecks } from "../contract/git/pull-request-checks-contract.ts";
import type { PrDetail, PrPatchReply } from "../contract/git/pull-request-detail-contract.ts";
import type { PrPart, PrSection } from "../contract/git/pull-request-facts-contract.ts";
import { PR_LIST_PAGE } from "../contract/git/pull-request-facts-contract.ts";
import type { PrList, PrListFilter } from "../contract/git/pull-request-list-contract.ts";
import type { PrApi } from "../pull-requests/pane/pr-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { rowMatches } from "../pull-requests/pane/filter/pr-filter-model.ts";
import { announcePr } from "./mock-pr-announce.ts";
import { filesOf, patchOf } from "./mock-pr-files.ts";
import { applyOverlay } from "./mock-pr-write-state.ts";
import {
  listRows,
  PENDING,
  RATE_LIMITED,
  RATE_RESET,
  REPO,
  sceneOf,
  type Scene,
} from "./mock-pr-scenes.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

const ALL_PARTS: readonly PrPart[] = ["header", "checks", "conversation", "files"];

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

function listOf(
  journal: MockJournal,
  projectId: string,
  cursor: string | null,
  filter: PrListFilter,
): PrList {
  const start = cursor === null ? 0 : Number(cursor);
  const rows = listRows()
    .filter((row) => rowMatches(row, filter))
    .slice(start, start + PR_LIST_PAGE);

  return {
    environment_id: journal.environmentId,
    project_id: projectId,
    repo: REPO,
    rows,
    next_cursor: null,
    stacks: [],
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

function rateLimited(journal: MockJournal): ApiResult<PrDetail> {
  const refused = rejection(journal, "gh_rate_limited", "GitHub is rate limiting this machine.");

  if (refused.kind !== "rejected") {
    return refused;
  }

  return { ...refused, error: { ...refused.error, reset_at: RATE_RESET } };
}

export function mockPrApi(journal: MockJournal, read: Run): PrApi {
  return {
    getPrList: (projectId, cursor, _refresh, filter) =>
      read(() => ok(200, listOf(journal, projectId, cursor, filter))),
    getPrDetail: (_projectId, number, refresh) =>
      read(() => {
        if (number === RATE_LIMITED) {
          return rateLimited(journal);
        }

        const detail = detailOf(journal, number);

        if (refresh) {
          announcePr(journal, number, detail.header.head_sha, ALL_PARTS);
        }

        return ok(200, detail);
      }),
    getPrChecks: (_projectId, number) =>
      read(() => {
        const checks: PrChecks = sceneFor(journal, number).checks;
        const section: PrSection<PrChecks> = { state: "ready", data: checks };

        if (number === PENDING) {
          polls.set(journal, pollsOf(journal) + 1);
        }

        return ok(200, section);
      }),
    getPrTeams: () =>
      read(() =>
        ok(200, {
          environment_id: journal.environmentId,
          org: REPO.split("/")[0] ?? "",
          teams: [
            { slug: "design", name: "Design" },
            { slug: "platform", name: "Platform" },
          ],
        }),
      ),
    getPrPatch: (_projectId, number, request) =>
      read(() => patchReply(journal, number, request.path, request.head)),
  };
}
