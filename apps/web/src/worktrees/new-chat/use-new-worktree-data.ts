import { useQuery, type UseQueryResult } from "@tanstack/react-query";
import { useMemo } from "react";

import type { AppSession } from "../../app/app-session.ts";
import type { BaseList } from "../../contract/git/worktree-base-contract.ts";
import { conversationsQuery } from "../../conversations/use-conversations.ts";
import { DEFAULT_PREFIX } from "./branch-name.ts";
import { reuseRows, reuseUnavailable, type ReuseRow } from "./worktree-reuse-model.ts";
import { worktreesQuery } from "../use-worktrees.ts";
import { basesQuery, reusableQuery, worktreeSettingsQuery } from "../worktree-queries.ts";

type NewWorktreeData = {
  bases: UseQueryResult<BaseList>;
  rows: readonly ReuseRow[];
  prefix: string;
  reuseFailed: boolean;
};

/* settings are owner-only; the default prefix stands in */
export function useNewWorktreeData(session: AppSession, projectId: string): NewWorktreeData {
  const bases = useQuery(basesQuery(session, projectId));
  const reusable = useQuery(reusableQuery(session, projectId));
  const worktrees = useQuery(worktreesQuery(session, projectId));
  const chats = useQuery(conversationsQuery(session));
  const settings = useQuery(worktreeSettingsQuery(session));
  const rows = useMemo(() => {
    const titles = new Map((chats.data ?? []).map((chat) => [chat.conversation_id, chat.title]));

    return reuseRows(reusable.data?.worktrees ?? [], worktrees.data?.worktrees ?? [], titles);
  }, [reusable.data, worktrees.data, chats.data]);

  return {
    bases,
    rows,
    prefix: settings.data?.worktree_branch_prefix ?? DEFAULT_PREFIX,
    reuseFailed: reuseUnavailable([reusable, worktrees]),
  };
}
