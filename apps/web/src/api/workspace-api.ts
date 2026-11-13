import type {
  ArchiveConversation,
  ArchiveReply,
} from "../contract/conversation/conversation-archive-contract.ts";
import type { ConversationList } from "../contract/conversation/conversation-contract.ts";
import type { BrowsePage } from "../contract/workspace/browse-contract.ts";
import type {
  GitActionReply,
  GitActionRequest,
  GitMergeOptions,
} from "../contract/git/git-action-contract.ts";
import type { DiffReply, PublishBody, PublishReply } from "../contract/git/git-contract.ts";
import type { GitBranchList, GitStatusReply } from "../contract/git/git-status-contract.ts";
import type {
  CloneProject,
  CreateProject,
  OpenProject,
  ProjectList,
  ProjectReply,
  UpdateProject,
} from "../contract/workspace/project-contract.ts";
import type { OkReply } from "../contract/conversation/reply-contract.ts";
import type { TurnDiffReply, TurnList, TurnUntil } from "../contract/git/turn-diff-contract.ts";
import type { TurnPatchReply } from "../contract/git/turn-patch-contract.ts";
import type { RemoveWorktreeReply, WorktreeList } from "../contract/git/worktree-contract.ts";
import type { ApiResult } from "./api-result.ts";

export type WorkspaceGitApi = {
  listWorktrees(projectId: string | null): Promise<ApiResult<WorktreeList>>;
  removeWorktree(worktreeId: string): Promise<ApiResult<RemoveWorktreeReply>>;
  getDiff(conversationId: string): Promise<ApiResult<DiffReply>>;
  /* stored rows only; no git runs */
  getTurnDiffs(conversationId: string): Promise<ApiResult<TurnList>>;
  getTurnDiff(
    conversationId: string,
    runId: string,
    until: TurnUntil,
  ): Promise<ApiResult<TurnDiffReply>>;
  /* abortable when the file scrolls away */
  getTurnPatch(
    conversationId: string,
    runId: string,
    until: TurnUntil,
    file: TurnPatchRequest,
    signal?: AbortSignal,
  ): Promise<ApiResult<TurnPatchReply>>;
  publish(conversationId: string, body: PublishBody): Promise<ApiResult<PublishReply>>;
  /* local read; never waits on the network */
  gitStatus(conversationId: string): Promise<ApiResult<GitStatusReply>>;
  /* fetch and PR lookup, then the same read */
  gitRefresh(conversationId: string): Promise<ApiResult<GitStatusReply>>;
  gitBranches(conversationId: string, q: string): Promise<ApiResult<GitBranchList>>;
  gitMergeOptions(conversationId: string): Promise<ApiResult<GitMergeOptions>>;
  gitAction(conversationId: string, request: GitActionRequest): Promise<ApiResult<GitActionReply>>;
};

type ProjectQuery = { q: string; cursor: string | null };

/* path is relative to the environment's home */
type BrowseQuery = { path: string; q: string; cursor: string | null };

/* now scope names the tree its list used */
export type TurnPatchRequest = {
  path: string;
  oldPath: string | null;
  tree: string | null;
  /* hex bytes of names that are not utf-8 */
  pathHex?: string;
  oldPathHex?: string;
};

export type WorkspaceCoreApi = {
  listProjects(query: ProjectQuery): Promise<ApiResult<ProjectList>>;
  createProject(body: CreateProject): Promise<ApiResult<ProjectReply>>;
  openProject(body: OpenProject): Promise<ApiResult<ProjectReply>>;
  cloneProject(body: CloneProject): Promise<ApiResult<ProjectReply>>;
  /* 204 whether or not a clone ran */
  cancelClone(projectId: string): Promise<ApiResult<null>>;
  updateProject(projectId: string, body: UpdateProject): Promise<ApiResult<ProjectReply>>;
  removeProject(projectId: string): Promise<ApiResult<OkReply>>;
  browse(query: BrowseQuery): Promise<ApiResult<BrowsePage>>;
  listArchivedConversations(): Promise<ApiResult<ConversationList>>;
  archiveConversation(
    conversationId: string,
    body: ArchiveConversation,
  ): Promise<ApiResult<ArchiveReply>>;
  unarchiveConversation(conversationId: string): Promise<ApiResult<ArchiveReply>>;
};

export type WorkspaceApi = WorkspaceCoreApi & WorkspaceGitApi;

export const PROJECT_PAGE_LIMIT = 50;

export const BROWSE_PAGE_LIMIT = 200;
