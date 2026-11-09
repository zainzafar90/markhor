import { chatPath, json, projectPath, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import { readBaseList, type BaseList } from "../contract/git/worktree-base-contract.ts";
import {
  readBranchRenamedReply,
  readForceRemoveReply,
  readMovedFolderReply,
  readReusableList,
  readWorktreeSetup,
  type BranchRenamedReply,
  type ForceRemove,
  type ForceRemoveReply,
  type MovedFolderReply,
  type ReusableList,
  type WorktreeSetup,
} from "../contract/git/worktree-edit-contract.ts";
import {
  readProjectEnvCopy,
  readProjectMergeMethod,
  readProjectNewChats,
  readWorktreeSettings,
  type ProjectEnvCopy,
  type ProjectMergeMethod,
  type ProjectNewChats,
  type SetProjectEnvCopy,
  type SetProjectMergeMethod,
  type SetProjectNewChats,
  type SetWorktreeSettings,
  type WorktreeSettings,
} from "../contract/git/worktree-settings-contract.ts";
import {
  readCleanupReport,
  type CleanupReport,
  type CleanupRequest,
} from "../contract/git/worktree-cleanup-contract.ts";

/* git runs on the server; outwait its timeouts */
const GIT_MS = 60_000;

export type WorktreeApi = {
  listBases(projectId: string): Promise<ApiResult<BaseList>>;
  listReusableWorktrees(projectId: string): Promise<ApiResult<ReusableList>>;
  getWorktreeSettings(): Promise<ApiResult<WorktreeSettings>>;
  setWorktreeSettings(body: SetWorktreeSettings): Promise<ApiResult<WorktreeSettings>>;
  getEnvCopy(projectId: string): Promise<ApiResult<ProjectEnvCopy>>;
  setEnvCopy(projectId: string, body: SetProjectEnvCopy): Promise<ApiResult<ProjectEnvCopy>>;
  getNewChats(projectId: string): Promise<ApiResult<ProjectNewChats>>;
  setNewChats(projectId: string, body: SetProjectNewChats): Promise<ApiResult<ProjectNewChats>>;
  getMergeMethod(projectId: string): Promise<ApiResult<ProjectMergeMethod>>;
  setMergeMethod(
    projectId: string,
    body: SetProjectMergeMethod,
  ): Promise<ApiResult<ProjectMergeMethod>>;
  renameBranch(worktreeId: string, branch: string): Promise<ApiResult<BranchRenamedReply>>;
  forceRemoveWorktree(worktreeId: string, body: ForceRemove): Promise<ApiResult<ForceRemoveReply>>;
  cleanupWorktrees(body: CleanupRequest): Promise<ApiResult<CleanupReport>>;
  getWorktreeSetup(conversationId: string): Promise<ApiResult<WorktreeSetup>>;
  cancelWorktreeSetup(conversationId: string): Promise<ApiResult<WorktreeSetup>>;
  rerunWorktreeSetup(conversationId: string): Promise<ApiResult<WorktreeSetup>>;
  moveToLocal(conversationId: string): Promise<ApiResult<MovedFolderReply>>;
  moveToWorktree(conversationId: string): Promise<ApiResult<MovedFolderReply>>;
};

function setup(conversationId: string, tail: string): string {
  return chatPath(conversationId, `worktree-setup${tail}`);
}

export function createHttpWorktreeApi(call: HttpCall): WorktreeApi {
  const id = encodeURIComponent;

  return {
    listBases: (projectId) =>
      call("GET", projectPath(projectId, "bases"), json(readBaseList), undefined, GIT_MS),
    listReusableWorktrees: (projectId) =>
      call("GET", projectPath(projectId, "reusable-worktrees"), json(readReusableList)),
    getWorktreeSettings: () => call("GET", "/v1/settings/worktrees", json(readWorktreeSettings)),
    setWorktreeSettings: (body) =>
      call("POST", "/v1/settings/worktrees", json(readWorktreeSettings), body),
    getEnvCopy: (projectId) =>
      call("GET", projectPath(projectId, "worktree-env-copy"), json(readProjectEnvCopy)),
    setEnvCopy: (projectId, body) =>
      call("POST", projectPath(projectId, "worktree-env-copy"), json(readProjectEnvCopy), body),
    getNewChats: (projectId) =>
      call("GET", projectPath(projectId, "new-chats"), json(readProjectNewChats)),
    setNewChats: (projectId, body) =>
      call("POST", projectPath(projectId, "new-chats"), json(readProjectNewChats), body),
    getMergeMethod: (projectId) =>
      call("GET", projectPath(projectId, "merge-method"), json(readProjectMergeMethod)),
    setMergeMethod: (projectId, body) =>
      call("POST", projectPath(projectId, "merge-method"), json(readProjectMergeMethod), body),
    renameBranch: (worktreeId, branch) =>
      call(
        "POST",
        `/v1/worktrees/${id(worktreeId)}/rename-branch`,
        json(readBranchRenamedReply),
        { branch },
        GIT_MS,
      ),
    forceRemoveWorktree: (worktreeId, body) =>
      call(
        "POST",
        `/v1/worktrees/${id(worktreeId)}/force-remove`,
        json(readForceRemoveReply),
        body,
        GIT_MS,
      ),
    cleanupWorktrees: (body) =>
      call("POST", "/v1/worktrees/cleanup", json(readCleanupReport), body, GIT_MS),
    getWorktreeSetup: (conversationId) =>
      call("GET", setup(conversationId, ""), json(readWorktreeSetup)),
    cancelWorktreeSetup: (conversationId) =>
      call("POST", setup(conversationId, "/cancel"), json(readWorktreeSetup), {}),
    rerunWorktreeSetup: (conversationId) =>
      call("POST", setup(conversationId, "/rerun"), json(readWorktreeSetup), {}),
    moveToLocal: (conversationId) =>
      call(
        "POST",
        chatPath(conversationId, "move-to-local"),
        json(readMovedFolderReply),
        {},
        GIT_MS,
      ),
    moveToWorktree: (conversationId) =>
      call(
        "POST",
        chatPath(conversationId, "move-to-worktree"),
        json(readMovedFolderReply),
        {},
        GIT_MS,
      ),
  };
}
