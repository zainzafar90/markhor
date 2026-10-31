import type { GitMergeOptions, MergeMethod } from "../contract/git/git-action-contract.ts";

const LABELS: Record<MergeMethod, string> = {
  merge: "Create merge commit",
  squash: "Squash and merge",
  rebase: "Rebase and merge",
};

export function mergeLabel(method: MergeMethod): string {
  return LABELS[method];
}

/* the user's pick while the repo still allows it, else the server's default */
export function shownMethod(options: GitMergeOptions, picked: MergeMethod | null): MergeMethod {
  return picked !== null && options.allowed.includes(picked) ? picked : options.default;
}
