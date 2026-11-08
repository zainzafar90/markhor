import { readGitMergeBody } from "./git-action-contract.ts";

export const GIT_MERGE_READERS: Record<string, (value: unknown) => unknown> = {
  "git-merge-request.json": readGitMergeBody,
  "git-merge-request-squash.json": readGitMergeBody,
  "git-merge-request-checks.json": readGitMergeBody,
};

export const GIT_MERGE_OPTIONAL: Record<string, readonly string[]> = {
  "git-merge-request.json": ["confirmed", "method", "checks"],
  "git-merge-request-squash.json": ["confirmed", "method", "checks"],
  "git-merge-request-checks.json": ["confirmed", "method", "checks"],
};
