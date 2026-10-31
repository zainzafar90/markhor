import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { Project } from "../contract/workspace/project-contract.ts";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import type { WorkspaceIndex } from "./use-workspace-index.ts";

/* where the open chat lives and works */
export type ChatWorkspace = {
  envKey: string;
  envLabel: string;
  multiEnv: boolean;
  summary: ConversationSummary | null;
  project: Project | null;
  worktree: WorktreeStatus | null;
  /* chats an agent in this chat started that are still running */
  runningAgents: number;
};

export function countRunningAgents(
  chats: readonly Pick<ConversationSummary, "started_by" | "status">[],
  conversationId: string,
): number {
  return chats.filter((chat) => chat.started_by === conversationId && chat.status === "running")
    .length;
}

/* chats being created resolve to their target environment */
export function chatWorkspace(
  index: WorkspaceIndex,
  creations: ReadonlyMap<string, CreationState>,
  conversationId: string,
  fallbackEnv: string,
): ChatWorkspace {
  const found = index.chat(conversationId);
  const envKey = found?.envKey ?? creations.get(conversationId)?.envKey ?? fallbackEnv;
  const summary = found?.summary ?? null;
  const env = index.envs.find((each) => each.key === envKey);

  return {
    envKey,
    envLabel: env?.label ?? envKey,
    multiEnv: index.envs.length > 1,
    summary,
    project: summary?.project_id ? index.project(envKey, summary.project_id) : null,
    worktree: summary?.worktree_id ? index.worktree(envKey, summary.worktree_id) : null,
    runningAgents: countRunningAgents(env?.chats ?? [], conversationId),
  };
}
