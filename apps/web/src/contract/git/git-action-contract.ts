import {
  fail,
  readExact,
  readOptionalFlag,
  readOptionalStr,
  readUuid,
  type Reader,
} from "../contract-reader.ts";
import { CHECKS_SUMMARIES, type ChecksSummary } from "./git-status-contract.ts";

const GIT_ACTION_KINDS = [
  "commit",
  "push",
  "open_pr",
  "merge",
  "publish",
  "switch",
  "new_branch",
  "fetch",
  "pull",
] as const;

export type GitActionKind = (typeof GIT_ACTION_KINDS)[number];

const GIT_PHASES = ["branch", "commit", "push", "pr", "merge", "fetch", "pull"] as const;

export type GitPhase = (typeof GIT_PHASES)[number];

const GIT_PHASE_STATES = ["started", "done", "failed"] as const;

type GitPhaseState = (typeof GIT_PHASE_STATES)[number];

/* journaled so every device sees the phase */
export type GitProgress = { action: GitActionKind; phase: GitPhase; state: GitPhaseState };

/* confirmed answers confirm_required; branch_off branches first */
export type GitCommitBody = {
  message: string | null;
  files: string[] | null;
  confirmed: boolean;
  branch_off: boolean;
};

type GitPushBody = { confirmed: boolean; branch_off: boolean };

type GitPrBody = { title: string | null; body: string | null };

export const MERGE_METHODS = ["merge", "squash", "rebase"] as const;

export type MergeMethod = (typeof MERGE_METHODS)[number];

/* null method means the remembered or default one */
export type GitMergeBody = {
  confirmed: boolean;
  method: MergeMethod | null;
  /* seen checks; worse now needs new yes */
  checks?: ChecksSummary | null;
  pr_number: number;
  head: string;
};

/* repo's allowed methods; default is a plain press */
export type GitMergeOptions = { allowed: MergeMethod[]; default: MergeMethod };

type GitBranchBody = { name: string };

/* fetch and pull take nothing; pull is fast-forward only */
type GitSyncBody = Record<string, never>;

export type GitActionRequest =
  | { action: "commit"; body: GitCommitBody }
  | { action: "push"; body: GitPushBody }
  | { action: "pr"; body: GitPrBody }
  | { action: "merge"; body: GitMergeBody }
  /* local merge; base is the one shown */
  | { action: "merge-base"; body: { base: string } }
  | { action: "switch" | "branch"; body: GitBranchBody }
  | { action: "fetch" | "pull"; body: GitSyncBody };

/* done false means there was nothing to do */
export type GitActionReply = {
  environment_id: string;
  conversation_id: string;
  action: GitActionKind;
  done: boolean;
  branch: string | null;
  commit: string | null;
  pr_url: string | null;
  pr_number: number | null;
  /* merge asked, host has not merged yet */
  queued: boolean;
};

function readFiles(reader: Reader): string[] | null {
  const files = reader.raw("files");

  if (files === undefined || files === null) {
    return null;
  }

  return reader
    .list("files")
    .map((item, index) =>
      typeof item === "string" ? item : fail(`git_commit.files[${index}]`, "expected string"),
    );
}

export function readGitProgress(value: unknown, path: string): GitProgress {
  const progress = readExact(value, path, ["action", "phase", "state"]);

  return {
    action: progress.oneOf("action", GIT_ACTION_KINDS),
    phase: progress.oneOf("phase", GIT_PHASES),
    state: progress.oneOf("state", GIT_PHASE_STATES),
  };
}

export function readGitCommitBody(value: unknown): GitCommitBody {
  const body = readExact(value, "git_commit", [], ["message", "files", "confirmed", "branch_off"]);

  return {
    message: readOptionalStr(body, "message"),
    files: readFiles(body),
    confirmed: readOptionalFlag(body, "confirmed"),
    branch_off: readOptionalFlag(body, "branch_off"),
  };
}

export function readGitPushBody(value: unknown): GitPushBody {
  const body = readExact(value, "git_push", [], ["confirmed", "branch_off"]);

  return {
    confirmed: readOptionalFlag(body, "confirmed"),
    branch_off: readOptionalFlag(body, "branch_off"),
  };
}

export function readGitPrBody(value: unknown): GitPrBody {
  const body = readExact(value, "git_pr", [], ["title", "body"]);

  return { title: readOptionalStr(body, "title"), body: readOptionalStr(body, "body") };
}

export function readGitMergeBody(value: unknown): GitMergeBody {
  const body = readExact(
    value,
    "git_merge",
    ["pr_number", "head"],
    ["confirmed", "method", "checks"],
  );

  return {
    confirmed: readOptionalFlag(body, "confirmed"),
    method: body.nullableOneOf("method", MERGE_METHODS),
    checks: body.nullableOneOf("checks", CHECKS_SUMMARIES),
    pr_number: body.uint("pr_number"),
    head: body.str("head"),
  };
}

export function readGitMergeOptions(value: unknown): GitMergeOptions {
  const options = readExact(value, "git_merge_options", ["allowed", "default"]);

  return {
    allowed: options.list("allowed").map((item, index) => {
      const found = MERGE_METHODS.find((method) => method === item);

      return found ?? fail(`git_merge_options.allowed[${index}]`, "expected a merge method");
    }),
    default: options.oneOf("default", MERGE_METHODS),
  };
}

export function readGitBranchBody(value: unknown): GitBranchBody {
  return { name: readExact(value, "git_branch", ["name"]).str("name") };
}

export function readGitSyncBody(value: unknown): GitSyncBody {
  readExact(value, "git_sync", []);

  return {};
}

export function readGitActionReply(value: unknown): GitActionReply {
  const reply = readExact(
    value,
    "git_action",
    [
      "environment_id",
      "conversation_id",
      "action",
      "done",
      "branch",
      "commit",
      "pr_url",
      "pr_number",
    ],
    ["queued"],
  );

  return {
    environment_id: readUuid(reply, "environment_id"),
    conversation_id: readUuid(reply, "conversation_id"),
    action: reply.oneOf("action", GIT_ACTION_KINDS),
    done: reply.bool("done"),
    branch: reply.nullableStr("branch"),
    commit: reply.nullableStr("commit"),
    pr_url: reply.nullableStr("pr_url"),
    pr_number: reply.nullableUint("pr_number"),
    queued: readOptionalFlag(reply, "queued"),
  };
}
