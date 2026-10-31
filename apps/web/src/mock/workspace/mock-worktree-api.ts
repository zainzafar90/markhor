import type { WorktreeApi } from "../../worktrees/worktree-api.ts";
import type { MockJournal } from "../mock-journal.ts";
import type { Run } from "../mock-reply.ts";
import {
  getMockEnvCopy,
  getMockWorktreeSettings,
  listMockBases,
  listMockReusable,
  setMockEnvCopy,
  setMockWorktreeSettings,
} from "./mock-worktree-config.ts";
import { getMockNewChats, setMockNewChats } from "./mock-new-chats.ts";
import { cleanupMock, forceRemoveMock, renameMockBranch } from "./mock-worktree-edit.ts";
import {
  cancelMockSetup,
  getMockSetup,
  moveMockToLocal,
  moveMockToWorktree,
  rerunMockSetup,
} from "./mock-worktree-move.ts";

export function mockWorktreeApi(journal: MockJournal, read: Run, write: Run): WorktreeApi {
  return {
    listBases: (projectId) => read(() => listMockBases(journal, projectId)),
    listReusableWorktrees: (projectId) => read(() => listMockReusable(journal, projectId)),
    getWorktreeSettings: () => read(() => getMockWorktreeSettings(journal)),
    setWorktreeSettings: (body) => write(() => setMockWorktreeSettings(journal, body)),
    getEnvCopy: (projectId) => read(() => getMockEnvCopy(journal, projectId)),
    setEnvCopy: (projectId, body) => write(() => setMockEnvCopy(journal, projectId, body)),
    getNewChats: (projectId) => read(() => getMockNewChats(journal, projectId)),
    setNewChats: (projectId, body) => write(() => setMockNewChats(journal, projectId, body)),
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
