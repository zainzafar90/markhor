import { readExact } from "../contract-reader.ts";
import { readGitMergeBody } from "./git-action-contract.ts";
import { readProjectMergeMethod, readSetProjectMergeMethod } from "./worktree-settings-contract.ts";

function readGitMergeBaseBody(value: unknown): { base: string } {
  return { base: readExact(value, "git_merge_base", ["base"]).str("base") };
}

export const GIT_MERGE_READERS: Record<string, (value: unknown) => unknown> = {
  "git-merge-request.json": readGitMergeBody,
  "git-merge-request-squash.json": readGitMergeBody,
  "git-merge-request-checks.json": readGitMergeBody,
  "git-merge-base-request.json": readGitMergeBaseBody,
  "project-merge-method.json": readProjectMergeMethod,
  "project-merge-method-set.json": readSetProjectMergeMethod,
};

export const GIT_MERGE_OPTIONAL: Record<string, readonly string[]> = {
  "git-merge-request.json": ["confirmed", "method", "checks"],
  "git-merge-request-squash.json": ["confirmed", "method", "checks"],
  "git-merge-request-checks.json": ["confirmed", "method", "checks"],
};
