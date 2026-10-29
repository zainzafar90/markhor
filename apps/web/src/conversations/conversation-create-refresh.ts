export function createRefresh(
  envKey: string,
  projectId: string | null,
  conversationId: string,
): (query: { queryKey: readonly unknown[] }) => boolean {
  return ({ queryKey: key }) => {
    if (key[0] !== "env" || key[1] !== envKey) {
      return false;
    }

    if (key[2] === "conversations") {
      return true;
    }

    if (["worktree-setup", "git-status"].includes(String(key[2]))) {
      return key[3] === conversationId;
    }

    if (projectId === null) {
      return false;
    }

    if (key[2] === "worktrees") {
      return key[3] === "all" || key[3] === projectId;
    }

    return ["worktree-bases", "worktree-reusable"].includes(String(key[2])) && key[3] === projectId;
  };
}
