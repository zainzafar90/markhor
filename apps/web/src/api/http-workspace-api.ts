import { readArchiveReply } from "../contract/conversation/conversation-archive-contract.ts";
import { readConversationList } from "../contract/conversation/conversation-contract.ts";
import { readBrowsePage } from "../contract/workspace/browse-contract.ts";
import { readGitActionReply, readGitMergeOptions } from "../contract/git/git-action-contract.ts";
import { readDiffReply, readPublishReply } from "../contract/git/git-contract.ts";
import { readGitBranchList, readGitStatusReply } from "../contract/git/git-status-contract.ts";
import { readProjectList, readProjectReply } from "../contract/workspace/project-contract.ts";
import { readOkReply } from "../contract/conversation/reply-contract.ts";
import {
  readTurnDiffReply,
  readTurnList,
  type TurnUntil,
} from "../contract/git/turn-diff-contract.ts";
import { readTurnPatchReply } from "../contract/git/turn-patch-contract.ts";
import { readRemoveWorktreeReply, readWorktreeList } from "../contract/git/worktree-contract.ts";
import { chatPath, json, projectPath, type HttpCall } from "./http-call.ts";
import {
  BROWSE_PAGE_LIMIT,
  PROJECT_PAGE_LIMIT,
  type TurnPatchRequest,
  type WorkspaceApi,
} from "./workspace-api.ts";

/* client waits past the server's git timeouts */
const GIT_MS = 60_000;
const PUBLISH_MS = 8 * 60_000;
const CLONE_MS = 11 * 60_000;

function pageQuery(q: string, cursor: string | null, limit: number): URLSearchParams {
  const query = new URLSearchParams({ limit: String(limit) });

  if (q !== "") {
    query.set("q", q);
  }

  if (cursor !== null) {
    query.set("cursor", cursor);
  }

  return query;
}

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

export function createHttpWorkspaceApi(call: HttpCall): WorkspaceApi {
  const id = encodeURIComponent;

  return {
    listProjects: ({ q, cursor }) =>
      call(
        "GET",
        `/v1/projects?${pageQuery(q, cursor, PROJECT_PAGE_LIMIT)}`,
        json(readProjectList),
      ),
    createProject: (body) => call("POST", "/v1/projects", json(readProjectReply), body, GIT_MS),
    openProject: (body) => call("POST", "/v1/projects/open", json(readProjectReply), body),
    cloneProject: (body) =>
      call("POST", "/v1/projects/clone", json(readProjectReply), body, CLONE_MS),
    updateProject: (projectId, body) =>
      call("POST", projectPath(projectId, "update"), json(readProjectReply), body),
    removeProject: (projectId) => call("POST", projectPath(projectId, "remove"), json(readOkReply)),
    browse: ({ path, q, cursor }) => {
      const query = pageQuery(q, cursor, BROWSE_PAGE_LIMIT);

      if (path !== "") {
        query.set("path", path);
      }

      return call("GET", `/v1/browse?${query}`, json(readBrowsePage));
    },
    listArchivedConversations: () =>
      call("GET", "/v1/conversations?archived=true", json(readConversationList)),
    archiveConversation: (conversationId, body) =>
      call("POST", chatPath(conversationId, "archive"), json(readArchiveReply), body, GIT_MS),
    unarchiveConversation: (conversationId) =>
      call("POST", chatPath(conversationId, "unarchive"), json(readArchiveReply)),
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
