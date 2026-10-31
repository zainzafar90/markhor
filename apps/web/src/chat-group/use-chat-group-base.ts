import { useQuery } from "@tanstack/react-query";
import { useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { BaseList } from "../contract/git/worktree-base-contract.ts";
import { initialBase } from "../worktrees/new-chat/base-picker-model.ts";
import { worktreesQuery } from "../worktrees/use-worktrees.ts";
import { basesQuery } from "../worktrees/worktree-queries.ts";
import {
  baseScope,
  baseView,
  syncPick,
  type BasePick,
  type BaseView,
} from "./chat-group-base-model.ts";

export type ChatGroupBase = BaseView & {
  list: BaseList | undefined;
  source: string | null;
  choose(name: string): void;
};

export function useChatGroupBase(
  session: AppSession,
  projectId: string | null,
  worktreeId: string | null,
  active: boolean,
): ChatGroupBase {
  const scope = baseScope(projectId, active);
  const [stored, setStored] = useState<BasePick>({ scope, value: null });
  const pick = syncPick(stored, scope);
  const enabled = scope !== null;
  const bases = useQuery({ ...basesQuery(session, projectId ?? ""), enabled });
  const worktrees = useQuery({ ...worktreesQuery(session, projectId), enabled });
  const list = bases.data;
  const source =
    worktrees.data?.worktrees.find((each) => each.worktree_id === worktreeId)?.branch ?? null;

  if (pick !== stored) {
    setStored(pick);
  }

  const view = baseView({
    picked: pick.value,
    source,
    initial: list === undefined ? null : initialBase(list),
    loading: enabled && (bases.isPending || (worktreeId !== null && worktrees.isPending)),
    failure: bases.isError ? bases.error.message : null,
  });

  return { ...view, list, source, choose: (name) => setStored({ scope, value: name }) };
}
