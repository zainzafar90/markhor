import { readGitActionReply, readGitMergeOptions } from "../../contract/git/git-action-contract.ts";
import { readDiffReply, readPublishReply } from "../../contract/git/git-contract.ts";
import { readGitBranchList, readGitStatusReply } from "../../contract/git/git-status-contract.ts";
import {
  readTurnDiffReply,
  readTurnList,
  type TurnUntil,
} from "../../contract/git/turn-diff-contract.ts";
import { readTurnPatchReply } from "../../contract/git/turn-patch-contract.ts";
import { readRemoveWorktreeReply, readWorktreeList } from "../../contract/git/worktree-contract.ts";
import { chatPath, json, type HttpCall } from "../http-call.ts";
import type { TurnPatchRequest, WorkspaceGitApi } from "../workspace-api.ts";

/* client waits past the server's git timeouts */
const GIT_MS = 60_000;
const PUBLISH_MS = 8 * 60_000;

function untilParam(until: TurnUntil): string {
  return until.kind === "run" ? encodeURIComponent(until.run_id) : until.kind;
}

function patchQuery(until: TurnUntil, file: TurnPatchRequest): URLSearchParams {
  const query = new URLSearchParams({ to: untilParam(until), path: file.path });

  if (file.oldPath !== null) {
    query.set("old_path", file.oldPath);
  }

  if (file.tree !== null) {
    query.set("tree", file.tree);
  }

  if (file.pathHex !== undefined) {
    query.set("path_hex", file.pathHex);
  }

  if (file.oldPathHex !== undefined) {
    query.set("old_path_hex", file.oldPathHex);
  }

  return query;
}

export function createHttpWorkspaceGitApi(call: HttpCall): WorkspaceGitApi {
  const id = encodeURIComponent;

  return {
    listWorktrees: (projectId) =>
      call(
        "GET",
        projectId === null ? "/v1/worktrees" : `/v1/worktrees?project_id=${id(projectId)}`,
        json(readWorktreeList),
        undefined,
        GIT_MS,
      ),
    removeWorktree: (worktreeId) =>
      call(
        "POST",
        `/v1/worktrees/${id(worktreeId)}/remove`,
        json(readRemoveWorktreeReply),
        undefined,
        GIT_MS,
      ),
    getDiff: (conversationId) =>
      call("GET", chatPath(conversationId, "diff"), json(readDiffReply), undefined, GIT_MS),
    getTurnDiffs: (conversationId) =>
      call("GET", chatPath(conversationId, "turn-diffs"), json(readTurnList)),
    getTurnDiff: (conversationId, runId, until) =>
      call(
        "GET",
        `${chatPath(conversationId, `turn-diffs/${id(runId)}`)}?to=${untilParam(until)}`,
        json(readTurnDiffReply),
        undefined,
        GIT_MS,
      ),
    getTurnPatch: (conversationId, runId, until, file, signal) =>
      call(
        "GET",
        `${chatPath(conversationId, `turn-diffs/${id(runId)}/patch`)}?${patchQuery(until, file)}`,
        json(readTurnPatchReply),
        undefined,
        GIT_MS,
        signal,
      ),
    publish: (conversationId, body) =>
      call("POST", chatPath(conversationId, "publish"), json(readPublishReply), body, PUBLISH_MS),
    gitStatus: (conversationId) =>
      call(
        "GET",
        chatPath(conversationId, "git/status"),
        json(readGitStatusReply),
        undefined,
        GIT_MS,
      ),
    gitRefresh: (conversationId) =>
      call("POST", chatPath(conversationId, "git/refresh"), json(readGitStatusReply), {}, GIT_MS),
    gitBranches: (conversationId, q) =>
      call(
        "GET",
        `${chatPath(conversationId, "git/branches")}?${new URLSearchParams({ q })}`,
        json(readGitBranchList),
        undefined,
        GIT_MS,
      ),
    gitMergeOptions: (conversationId) =>
      call(
        "GET",
        chatPath(conversationId, "git/merge-options"),
        json(readGitMergeOptions),
        undefined,
        GIT_MS,
      ),
    gitAction: (conversationId, request) =>
      call(
        "POST",
        chatPath(conversationId, `git/${request.action}`),
        json(readGitActionReply),
        request.body,
        PUBLISH_MS,
      ),
  };
}
