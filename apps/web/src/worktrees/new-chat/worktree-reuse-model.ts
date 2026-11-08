import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";
import type { ReusableWorktree } from "../../contract/git/worktree-edit-contract.ts";

export type ReuseRow = {
  id: string;
  branch: string;
  title: string;
  base: string;
  /* null: free to continue in */
  busy: string | null;
};

function busyReason(worktree: WorktreeStatus, titles: ReadonlyMap<string, string>): string {
  const title = titles.get(worktree.conversation_id);

  return title === undefined ? "In use by an open chat" : `In use by “${title}”`;
}

/* server's free ones, then active folders with chats */
export function reuseRows(
  reusable: readonly ReusableWorktree[],
  worktrees: readonly WorktreeStatus[],
  titles: ReadonlyMap<string, string>,
): ReuseRow[] {
  const free = reusable.map((each): ReuseRow => ({
    id: each.worktree_id,
    branch: each.branch,
    title: each.title,
    base: each.base_branch,
    busy: null,
  }));
  const offered = new Set(free.map((row) => row.id));
  const busy = worktrees
    .filter((each) => each.kind === "folder" && each.state === "active")
    .filter((each) => !offered.has(each.worktree_id))
    .map((each): ReuseRow => ({
      id: each.worktree_id,
      branch: each.branch,
      title: titles.get(each.conversation_id) ?? each.branch,
      base: each.base_branch,
      busy: busyReason(each, titles),
    }));

  return [...free, ...busy];
}

/* failed load is not an empty list */
export function reuseUnavailable(loads: readonly { isError: boolean }[]): boolean {
  return loads.some((load) => load.isError);
}
