import { useQuery } from "@tanstack/react-query";
import { useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { BaseList } from "../contract/worktree-base-contract.ts";
import { initialBase } from "../worktrees/new-chat/base-picker-model.ts";
import { basesQuery } from "../worktrees/worktree-queries.ts";

export type FanOutBase = {
  list: BaseList | undefined;
  loading: boolean;
  error: string | null;
  value: string | null;
  choose(name: string): void;
};

/* the query runs only while worktree compare is open */
export function useFanOutBase(
  session: AppSession,
  projectId: string | null,
  active: boolean,
): FanOutBase {
  const [picked, setPicked] = useState<string | null>(null);
  const query = useQuery({
    ...basesQuery(session, projectId ?? ""),
    enabled: active && projectId !== null,
  });
  const list = query.data;

  return {
    list,
    loading: query.isPending && active,
    error: query.isError ? query.error.message : null,
    value: picked ?? (list === undefined ? null : initialBase(list)),
    choose: setPicked,
  };
}
