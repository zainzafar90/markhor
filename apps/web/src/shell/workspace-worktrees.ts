import type { WorktreeList, WorktreeStatus } from "../contract/git/worktree-contract.ts";

export type WorktreeLookup = (envKey: string, worktreeId: string) => WorktreeStatus | null;

/* once per index update; palette looks up per chat */
export function worktreeLookup(
  envKeys: readonly string[],
  lists: readonly (WorktreeList | undefined)[],
): WorktreeLookup {
  const byEnv = new Map(
    envKeys.map((key, at) => [
      key,
      new Map((lists[at]?.worktrees ?? []).map((each) => [each.worktree_id, each])),
    ]),
  );

  return (envKey, worktreeId) => byEnv.get(envKey)?.get(worktreeId) ?? null;
}
