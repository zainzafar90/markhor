import { useQuery } from "@tanstack/react-query";

import { useAppSession } from "../../app/app-context.tsx";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { gitStatusQuery } from "../../git/use-git-status.ts";
import type { BranchChipParts } from "../../worktrees/chip/branch-chip-model.ts";
import { worktreesQuery } from "../../worktrees/use-worktrees.ts";
import { deckBranch } from "./deck-branch-model.ts";

export function useDeckBranch(row: ChatRow): BranchChipParts | null {
  const session = useAppSession();
  const worktrees = useQuery({ ...worktreesQuery(session, null), enabled: false });
  const status = useQuery({ ...gitStatusQuery(session, row.id), enabled: row.known });
  const worktree = worktrees.data?.worktrees.find((item) => item.conversation_id === row.id);

  return deckBranch(row, status.data ?? null, worktree ?? null);
}
