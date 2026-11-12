import {
  useQueries,
  useQueryClient,
  type QueryClient,
  type UseQueryResult,
} from "@tanstack/react-query";
import { useMemo, useSyncExternalStore } from "react";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { Project } from "../contract/workspace/project-contract.ts";
import type { WorktreeList, WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { draftRecord, subscribeDrafts } from "../conversations/empty-chat-record.ts";
import { withoutDrafts, type DraftRecord } from "../conversations/draft/hidden-draft-chat.ts";
import { conversationsQuery } from "../conversations/use-conversations.ts";
import type { EnvSnapshot } from "../conversations/sidebar-chat-rows.ts";
import { useEnvironments, useEnvironmentStatuses } from "../environments/environments-context.tsx";
import { projectsQuery, type ProjectPages } from "../projects/use-projects.ts";
import { worktreesQuery } from "../worktrees/use-worktrees.ts";
import { worktreeLookup } from "./workspace-worktrees.ts";

export type ChatsLoad =
  | { kind: "pending" }
  | { kind: "failed"; message: string; retry(): void }
  | { kind: "ready" };

/* what every environment has loaded, merged for lookups */
export type WorkspaceIndex = {
  envs: EnvSnapshot[];
  currentChats: ChatsLoad;
  allChatsSettled: boolean;
  allChatsAnswered: boolean;
  chat(id: string): { envKey: string; summary: ConversationSummary } | null;
  project(envKey: string, projectId: string): Project | null;
  worktree(envKey: string, worktreeId: string): WorktreeStatus | null;
};

/* stable combiners keep results referentially stable */
function dataOf<T>(results: UseQueryResult<T>[]): (T | undefined)[] {
  return results.map((result) => result.data);
}

function chatsOf(results: UseQueryResult<ConversationSummary[]>[]) {
  const [current] = results;

  return {
    data: results.map((result) => result.data),
    load: chatsLoad(current),
    settled: results.every((result) => result.isSuccess || result.isError),
    answered: results.every((result) => result.isSuccess),
  };
}

function chatsLoad(query: UseQueryResult<ConversationSummary[]> | undefined): ChatsLoad {
  if (!query || query.isPending) {
    return { kind: "pending" };
  }

  if (query.isError) {
    return { kind: "failed", message: query.error.message, retry: () => void query.refetch() };
  }

  return { kind: "ready" };
}

function snapshots(
  keys: readonly { key: string; label: string; status: EnvSnapshot["status"] }[],
  chats: readonly (ConversationSummary[] | undefined)[],
  projects: readonly (ProjectPages | undefined)[],
  worktrees: readonly (WorktreeList | undefined)[],
  drafts: DraftRecord,
): EnvSnapshot[] {
  return keys.map((env, index) => ({
    ...env,
    projects: projects[index]?.projects ?? null,
    moreProjects: projects[index]?.more ?? false,
    chats: withoutDrafts(chats[index], drafts),
    worktrees: new Map(
      (worktrees[index]?.worktrees ?? []).map((worktree) => [worktree.worktree_id, worktree]),
    ),
  }));
}

/* filtered lists can hide the open project */
function cachedProject(
  queryClient: QueryClient,
  envKey: string,
  projectId: string,
): Project | null {
  const cached = queryClient.getQueriesData<ProjectPages>({
    queryKey: ["env", envKey, "projects"],
  });

  for (const [, data] of cached) {
    const found = data?.projects.find((item) => item.project_id === projectId);

    if (found) {
      return found;
    }
  }

  return null;
}

export function useWorkspaceIndex(q: string, pages: number): WorkspaceIndex {
  const { sessions } = useEnvironments();
  const queryClient = useQueryClient();
  const statuses = useEnvironmentStatuses();
  const chats = useQueries({ queries: sessions.map(conversationsQuery), combine: chatsOf });
  const drafts = useSyncExternalStore(subscribeDrafts, draftRecord);
  const projects = useQueries({
    queries: sessions.map((session) => projectsQuery(session, q, pages)),
    combine: dataOf<ProjectPages>,
  });
  const worktrees = useQueries({
    queries: sessions.map((session) => worktreesQuery(session, null)),
    combine: dataOf<WorktreeList>,
  });

  return useMemo((): WorkspaceIndex => {
    const keys = sessions.map((session) => ({
      key: session.environment.key,
      label: session.environment.label,
      status: statuses.get(session.environment.key) ?? "connecting",
    }));
    const envs = snapshots(keys, chats.data, projects, worktrees, drafts);
    const at = (envKey: string): number => keys.findIndex((env) => env.key === envKey);
    const worktree = worktreeLookup(
      keys.map((env) => env.key),
      worktrees,
    );

    return {
      envs,
      currentChats: chats.load,
      allChatsSettled: chats.settled,
      allChatsAnswered: chats.answered,
      chat(id) {
        for (const env of envs) {
          const summary = chats.data[at(env.key)]?.find((item) => item.conversation_id === id);

          if (summary) {
            return { envKey: env.key, summary };
          }
        }

        return null;
      },
      project: (envKey, projectId) =>
        projects[at(envKey)]?.projects.find((item) => item.project_id === projectId) ??
        cachedProject(queryClient, envKey, projectId),
      worktree,
    };
  }, [sessions, statuses, chats, projects, worktrees, queryClient, drafts]);
}
