import type { QueryClient } from "@tanstack/react-query";

import type { ConversationSummary } from "../../contract/conversation/conversation-contract.ts";
import type { WorktreeList } from "../../contract/git/worktree-contract.ts";
import type { CleanupReport } from "../../contract/git/worktree-cleanup-contract.ts";
import { conversationsKey, familyKey } from "../../environments/env-query-keys.ts";

export type ActionRefresh = {
  worktreeId?: string;
  conversationId?: string;
  projectId?: string;
  cleanup?: CleanupReport;
  settings?: true;
  envCopy?: string;
};

const CHAT_FAMILIES = new Set([
  "git-status",
  "git-refresh",
  "git-progress",
  "git-branches",
  "git-merge-options",
  "diff",
  "worktree-setup",
]);

export function refreshWorktreeAction(
  client: QueryClient,
  envKey: string,
  scope: ActionRefresh,
): Promise<void> {
  const ids = new Set(scope.cleanup?.removed.map((row) => row.worktree_id) ?? []);
  const chats = new Set<string>();
  const projects = new Set<string>();

  if (scope.worktreeId) {
    ids.add(scope.worktreeId);
  }

  if (scope.conversationId) {
    chats.add(scope.conversationId);
  }

  if (scope.projectId) {
    projects.add(scope.projectId);
  }

  const lists = client.getQueriesData<WorktreeList>({ queryKey: familyKey(envKey, "worktrees") });

  for (const [, list] of lists) {
    for (const row of list?.worktrees ?? []) {
      if (ids.has(row.worktree_id) || chats.has(row.conversation_id)) {
        ids.add(row.worktree_id);
        chats.add(row.conversation_id);
        projects.add(row.project_id);
      }
    }
  }

  const summaries = client.getQueryData<ConversationSummary[]>(conversationsKey(envKey));

  for (const chat of Array.isArray(summaries) ? summaries : []) {
    if (chat.worktree_id !== null && ids.has(chat.worktree_id)) {
      chats.add(chat.conversation_id);
    }

    if (chats.has(chat.conversation_id) && chat.project_id !== null) {
      projects.add(chat.project_id);
    }
  }

  const changed = ids.size > 0 || chats.size > 0 || projects.size > 0;

  return client.invalidateQueries({
    predicate: ({ queryKey: key }) => {
      if (key[0] !== "env" || key[1] !== envKey) {
        return false;
      }

      if (key[2] === "worktree-settings") {
        return scope.settings === true;
      }

      if (key[2] === "worktree-env-copy") {
        return scope.envCopy !== undefined && key[3] === scope.envCopy;
      }

      if (key[2] === "conversations" || key[2] === "archived") {
        return changed;
      }

      if (key[2] === "worktrees") {
        return changed && (key[3] === "all" || projects.has(String(key[3])));
      }

      if (key[2] === "worktree-reusable" || key[2] === "worktree-bases") {
        return projects.has(String(key[3]));
      }

      return CHAT_FAMILIES.has(String(key[2])) && chats.has(String(key[3]));
    },
  });
}
