import { DIFF_FILE_STATUSES, type DiffFileStatus } from "./git-contract.ts";
import { fail, readExact, readUuid } from "../contract-reader.ts";

export const PR_STATES = ["open", "draft", "merged", "closed"] as const;

export type PrState = (typeof PR_STATES)[number];

export const CHECKS_SUMMARIES = ["passing", "failing", "pending", "none"] as const;

export type ChecksSummary = (typeof CHECKS_SUMMARIES)[number];

const PR_UNAVAILABLE = ["gh_missing", "gh_logged_out", "unreachable", "not_github"] as const;

type PrUnavailable = (typeof PR_UNAVAILABLE)[number];

const FETCH_STATES = ["not_run", "done", "auth_failed", "failed"] as const;

type FetchState = (typeof FETCH_STATES)[number];

/* null until a refresh has asked the host */
export type PrSummary = {
  number: number;
  url: string;
  state: PrState | null;
  checks: ChecksSummary | null;
  head: string | null;
};

/* submodule: absent means a plain file */
export type GitChangedFile = {
  path: string;
  old_path: string | null;
  status: DiffFileStatus;
  submodule?: true;
};

export type GitStatusReply = {
  environment_id: string;
  conversation_id: string;
  folder: string;
  branch: string | null;
  base_branch: string;
  default_branch: string | null;
  detached: boolean;
  no_commits: boolean;
  remote: string | null;
  upstream: string | null;
  ahead: number | null;
  behind: number | null;
  uncommitted: number;
  /* null when git could not tell */
  unpushed: number | null;
  files: GitChangedFile[];
  files_truncated: boolean;
  pr: PrSummary | null;
  pr_unavailable: PrUnavailable | null;
  fetch: FetchState;
};

export type GitBranchList = {
  environment_id: string;
  conversation_id: string;
  current: string | null;
  branches: string[];
  truncated: boolean;
};

function readPr(value: unknown, path: string): PrSummary {
  const pr = readExact(value, path, ["number", "url", "state", "checks", "head"]);

  return {
    number: pr.uint("number"),
    url: pr.str("url"),
    state: pr.nullableOneOf("state", PR_STATES),
    checks: pr.nullableOneOf("checks", CHECKS_SUMMARIES),
    head: pr.nullableStr("head"),
  };
}

function readChangedFile(value: unknown, path: string): GitChangedFile {
  const file = readExact(value, path, ["path", "old_path", "status"], ["submodule"]);
  const read: GitChangedFile = {
    path: file.str("path"),
    old_path: file.nullableStr("old_path"),
    status: file.oneOf("status", DIFF_FILE_STATUSES),
  };

  return file.raw("submodule") === true ? { ...read, submodule: true } : read;
}

export function readGitStatusReply(value: unknown): GitStatusReply {
  const status = readExact(value, "git_status", [
    "environment_id",
    "conversation_id",
    "folder",
    "branch",
    "base_branch",
    "default_branch",
    "detached",
    "no_commits",
    "remote",
    "upstream",
    "ahead",
    "behind",
    "uncommitted",
    "unpushed",
    "files",
    "files_truncated",
    "pr",
    "pr_unavailable",
    "fetch",
  ]);
  const pr = status.raw("pr");

  return {
    environment_id: readUuid(status, "environment_id"),
    conversation_id: readUuid(status, "conversation_id"),
    folder: status.str("folder"),
    branch: status.nullableStr("branch"),
    base_branch: status.str("base_branch"),
    default_branch: status.nullableStr("default_branch"),
    detached: status.bool("detached"),
    no_commits: status.bool("no_commits"),
    remote: status.nullableStr("remote"),
    upstream: status.nullableStr("upstream"),
    ahead: status.nullableUint("ahead"),
    behind: status.nullableUint("behind"),
    uncommitted: status.uint("uncommitted"),
    unpushed: status.nullableUint("unpushed"),
    files: status
      .list("files")
      .map((item, index) => readChangedFile(item, `git_status.files[${index}]`)),
    files_truncated: status.bool("files_truncated"),
    pr: pr === null ? null : readPr(pr, "git_status.pr"),
    pr_unavailable: status.nullableOneOf("pr_unavailable", PR_UNAVAILABLE),
    fetch: status.oneOf("fetch", FETCH_STATES),
  };
}

export function readGitBranchList(value: unknown): GitBranchList {
  const list = readExact(value, "git_branches", [
    "environment_id",
    "conversation_id",
    "current",
    "branches",
    "truncated",
  ]);

  return {
    environment_id: readUuid(list, "environment_id"),
    conversation_id: readUuid(list, "conversation_id"),
    current: list.nullableStr("current"),
    branches: list
      .list("branches")
      .map((name, index) =>
        typeof name === "string"
          ? name
          : fail(`git_branches.branches[${index}]`, "expected string"),
      ),
    truncated: list.bool("truncated"),
  };
}
