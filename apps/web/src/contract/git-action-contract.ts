import { fail, readExact, readOptionalStr, readUuid, type Reader } from "./contract-reader.ts";

export const GIT_ACTION_KINDS = [
  "commit",
  "push",
  "open_pr",
  "merge",
  "publish",
  "switch",
  "new_branch",
] as const;

export type GitActionKind = (typeof GIT_ACTION_KINDS)[number];

export const GIT_PHASES = ["branch", "commit", "push", "pr", "merge"] as const;

export type GitPhase = (typeof GIT_PHASES)[number];

export const GIT_PHASE_STATES = ["started", "done", "failed"] as const;

export type GitPhaseState = (typeof GIT_PHASE_STATES)[number];

/* journaled so every device sees the phase */
export type GitProgress = { action: GitActionKind; phase: GitPhase; state: GitPhaseState };

/* confirmed answers a confirm_required; branch_off makes a branch first */
export type GitCommitBody = {
  message: string | null;
  files: string[] | null;
  confirmed: boolean;
  branch_off: boolean;
};

export type GitPushBody = { confirmed: boolean; branch_off: boolean };

export type GitPrBody = { title: string | null; body: string | null };

export const MERGE_METHODS = ["merge", "squash", "rebase"] as const;

export type MergeMethod = (typeof MERGE_METHODS)[number];

/* null method means the remembered or default one */
export type GitMergeBody = {
  confirmed: boolean;
  method: MergeMethod | null;
  pr_number: number;
  head: string;
};

/* what the repo allows now, and the method a plain press uses */
export type GitMergeOptions = { allowed: MergeMethod[]; default: MergeMethod };

export type GitBranchBody = { name: string };

export type GitActionRequest =
  | { action: "commit"; body: GitCommitBody }
  | { action: "push"; body: GitPushBody }
  | { action: "pr"; body: GitPrBody }
  | { action: "merge"; body: GitMergeBody }
  | { action: "switch" | "branch"; body: GitBranchBody };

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

function flag(reader: Reader, key: string): boolean {
  return reader.raw(key) === undefined ? false : reader.bool(key);
}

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
    confirmed: flag(body, "confirmed"),
    branch_off: flag(body, "branch_off"),
  };
}

export function readGitPushBody(value: unknown): GitPushBody {
  const body = readExact(value, "git_push", [], ["confirmed", "branch_off"]);

  return { confirmed: flag(body, "confirmed"), branch_off: flag(body, "branch_off") };
}

export function readGitPrBody(value: unknown): GitPrBody {
  const body = readExact(value, "git_pr", [], ["title", "body"]);

  return { title: readOptionalStr(body, "title"), body: readOptionalStr(body, "body") };
}

export function readGitMergeBody(value: unknown): GitMergeBody {
  const body = readExact(value, "git_merge", ["pr_number", "head"], ["confirmed", "method"]);

  return {
    confirmed: flag(body, "confirmed"),
    method: body.nullableOneOf("method", MERGE_METHODS),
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
    queued: flag(reply, "queued"),
  };
}
