import type { ApiResult } from "../../api/api-result.ts";
import type { WorktreeApi } from "../../worktrees/worktree-api.ts";
import type { MockJournal } from "../mock-journal.ts";
import type { MockDevicesOptions } from "../mock-devices.ts";
import { rejection, type Run } from "../mock-reply.ts";
import {
  getMockEnvCopy,
  getMockWorktreeSettings,
  listMockBases,
  listMockReusable,
  setMockEnvCopy,
  setMockWorktreeSettings,
} from "./mock-worktree-config.ts";
import { getMockMergeMethod, setMockMergeMethod } from "./mock-git-merge.ts";
import { getMockNewChats, setMockNewChats } from "./mock-new-chats.ts";
import { cleanupMock, forceRemoveMock, renameMockBranch } from "./mock-worktree-edit.ts";
import {
  cancelMockSetup,
  getMockSetup,
  moveMockToLocal,
  moveMockToWorktree,
  rerunMockSetup,
} from "./mock-worktree-move.ts";

export function mockWorktreeApi(
  journal: MockJournal,
  read: Run,
  write: Run,
  devices: MockDevicesOptions,
): WorktreeApi {
  /* the server refuses link-paired devices */
  const ownerWrite =
    <T>(change: () => ApiResult<T>) =>
    () =>
      devices.owner
        ? change()
        : rejection(journal, "owner_only", "only an owner device may change worktree settings");

  return {
    listBases: (projectId) => read(() => listMockBases(journal, projectId)),
    listReusableWorktrees: (projectId) => read(() => listMockReusable(journal, projectId)),
    getWorktreeSettings: () => read(() => getMockWorktreeSettings(journal)),
    setWorktreeSettings: (body) => write(ownerWrite(() => setMockWorktreeSettings(journal, body))),
    getEnvCopy: (projectId) => read(() => getMockEnvCopy(journal, projectId)),
    setEnvCopy: (projectId, body) =>
      write(ownerWrite(() => setMockEnvCopy(journal, projectId, body))),
    getNewChats: (projectId) => read(() => getMockNewChats(journal, projectId)),
    setNewChats: (projectId, body) =>
      write(ownerWrite(() => setMockNewChats(journal, projectId, body))),
    getMergeMethod: (projectId) => read(() => getMockMergeMethod(journal, projectId)),
    setMergeMethod: (projectId, body) =>
      write(ownerWrite(() => setMockMergeMethod(journal, projectId, body))),
    renameBranch: (worktreeId, branch) =>
      write(() => renameMockBranch(journal, worktreeId, branch)),
    forceRemoveWorktree: (worktreeId, body) =>
      write(() => forceRemoveMock(journal, worktreeId, body)),
    cleanupWorktrees: (body) => write(() => cleanupMock(journal, body)),
    getWorktreeSetup: (conversationId) => read(() => getMockSetup(journal, conversationId)),
    cancelWorktreeSetup: (conversationId) => write(() => cancelMockSetup(journal, conversationId)),
    rerunWorktreeSetup: (conversationId) => write(() => rerunMockSetup(journal, conversationId)),
    moveToLocal: (conversationId) => write(() => moveMockToLocal(journal, conversationId)),
    moveToWorktree: (conversationId) => write(() => moveMockToWorktree(journal, conversationId)),
  };
}
