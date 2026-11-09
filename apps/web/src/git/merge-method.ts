import type { GitMergeOptions, MergeMethod } from "../contract/git/git-action-contract.ts";

const LABELS: Record<MergeMethod, string> = {
  merge: "Create merge commit",
  squash: "Squash and merge",
  rebase: "Rebase and merge",
};

export function mergeLabel(method: MergeMethod): string {
  return LABELS[method];
}

/* pressing again on the project's method clears it */
export function nextProjectMethod(
  project: MergeMethod | null,
  shown: MergeMethod,
): MergeMethod | null {
  return project === shown ? null : shown;
}

export function shownMethod(options: GitMergeOptions, picked: MergeMethod | null): MergeMethod {
  return picked !== null && options.allowed.includes(picked) ? picked : options.default;
}
