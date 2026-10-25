import type { WorkspaceApi } from "../../api/workspace-api.ts";
import type { ApiResult } from "../../api/zenro-api.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok } from "../mock-reply.ts";
import { summarize } from "../mock-summary.ts";
import { archiveMock, unarchiveMock } from "./mock-archive.ts";
import { browseMock } from "./mock-browse.ts";
import { mockDiff, mockPublish } from "./mock-git.ts";
import { mockGitAction } from "./mock-git-actions.ts";
import { mockMergeOptions } from "./mock-git-merge.ts";
import { mockGitBranches, mockGitStatus } from "./mock-git-status.ts";
import { cloneMockProject, removeMockProject, updateMockProject } from "./mock-project-changes.ts";
import { createMockProject, listMockProjects, openMockProject } from "./mock-projects.ts";
import { mockTurnDiff, mockTurnList } from "./mock-turn-diff.ts";
import { mockTurnPatch } from "./mock-turn-patch.ts";
import { listMockWorktrees, removeMockWorktree } from "./mock-worktrees.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

/* read and write apply the mock network modes */
export function mockWorkspaceApi(journal: MockJournal, read: Run, write: Run): WorkspaceApi {
  return {
    listProjects: ({ q, cursor }) =>
      read(() => listMockProjects(journal, { q, cursor, limit: null })),
    createProject: (body) => write(() => createMockProject(journal, body)),
    openProject: (body) => write(() => openMockProject(journal, body)),
    cloneProject: (body) => write(() => cloneMockProject(journal, body)),
    updateProject: (projectId, body) => write(() => updateMockProject(journal, projectId, body)),
    removeProject: (projectId) => write(() => removeMockProject(journal, projectId)),
    browse: ({ path, q, cursor }) =>
      read(() => browseMock(journal, path, { q, cursor, limit: null })),
    listArchivedConversations: () =>
      read(() =>
        ok(200, { environment_id: journal.environmentId, conversations: summarize(journal, true) }),
      ),
    archiveConversation: (conversationId, body) =>
      write(() => archiveMock(journal, conversationId, body)),
    unarchiveConversation: (conversationId) => write(() => unarchiveMock(journal, conversationId)),
    listWorktrees: (projectId) => read(() => listMockWorktrees(journal, projectId)),
    removeWorktree: (worktreeId) => write(() => removeMockWorktree(journal, worktreeId)),
    getDiff: (conversationId) => read(() => mockDiff(journal, conversationId)),
    getTurnDiffs: (conversationId) => read(() => mockTurnList(journal, conversationId)),
    getTurnDiff: (conversationId, runId, until) =>
      read(() => mockTurnDiff(journal, conversationId, runId, until)),
    getTurnPatch: (conversationId, runId, until, file) =>
      read(() => mockTurnPatch(journal, conversationId, runId, until, file)),
    publish: (conversationId, body) => write(() => mockPublish(journal, conversationId, body)),
    gitStatus: (conversationId) => read(() => mockGitStatus(journal, conversationId, false)),
    gitRefresh: (conversationId) => write(() => mockGitStatus(journal, conversationId, true)),
    gitBranches: (conversationId, q) => read(() => mockGitBranches(journal, conversationId, q)),
    gitMergeOptions: (conversationId) => read(() => mockMergeOptions(journal, conversationId)),
    gitAction: (conversationId, request) =>
      write(() => mockGitAction(journal, conversationId, request)),
  };
}
