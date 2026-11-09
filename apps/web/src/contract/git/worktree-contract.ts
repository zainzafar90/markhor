import { fail, readExact, readTag, readUuid, type Reader } from "../contract-reader.ts";

/* branch: an in-folder chat's PR branch, no folder */
const WORKTREE_KINDS = ["folder", "branch"] as const;

export type WorktreeKind = (typeof WORKTREE_KINDS)[number];

export const WORKTREE_STATES = ["active", "merged", "abandoned", "removed"] as const;

export type WorktreeState = (typeof WORKTREE_STATES)[number];

const KEEP_REASONS = [
  "uncommitted_changes",
  "unpushed_commits",
  "not_merged",
  "run_active",
  "terminal_open",
  "shared",
] as const;

export type KeepReason = (typeof KEEP_REASONS)[number];

export type WorktreeFacts = {
  worktree_id: string;
  project_id: string;
  kind: WorktreeKind;
  path: string;
  branch: string;
  base_branch: string;
  base_commit: string;
};

export type Worktree = WorktreeFacts & {
  conversation_id: string;
  state: WorktreeState;
  pr_url: string | null;
  pr_number: number | null;
  created_at: string;
};

/* git counts null when git cannot tell */
export type WorktreeStatus = Worktree & {
  uncommitted: number | null;
  unpushed: number | null;
  size_bytes: number | null;
  /* true when the five-second cap truncates counting */
  size_approx?: boolean;
  /* newest file change; absent until measured */
  last_file_change?: string;
};

export type UntrackedWorktree = { project_id: string; path: string; branch: string | null };

export type WorktreeList = {
  environment_id: string;
  worktrees: WorktreeStatus[];
  untracked: UntrackedWorktree[];
};

export type RemoveOutcome = { outcome: "removed" } | { outcome: "kept"; reasons: KeepReason[] };

export type WorktreeRemoval = { worktree_id: string } & RemoveOutcome;

export type RemoveWorktreeReply = { environment_id: string } & WorktreeRemoval;

const FACT_KEYS = [
  "worktree_id",
  "project_id",
  "kind",
  "path",
  "branch",
  "base_branch",
  "base_commit",
];

const STATUS_KEYS = [
  ...FACT_KEYS,
  "conversation_id",
  "state",
  "pr_url",
  "pr_number",
  "created_at",
  "uncommitted",
  "unpushed",
  "size_bytes",
];

function factsOf(reader: Reader): WorktreeFacts {
  return {
    worktree_id: readUuid(reader, "worktree_id"),
    project_id: readUuid(reader, "project_id"),
    kind: reader.oneOf("kind", WORKTREE_KINDS),
    path: reader.str("path"),
    branch: reader.str("branch"),
    base_branch: reader.str("base_branch"),
    base_commit: reader.str("base_commit"),
  };
}

export function readWorktreeFacts(value: unknown, path: string): WorktreeFacts {
  return factsOf(readExact(value, path, FACT_KEYS));
}

function readStatus(value: unknown, path: string): WorktreeStatus {
  const status = readExact(value, path, STATUS_KEYS, ["size_approx", "last_file_change"]);

  return {
    ...factsOf(status),
    conversation_id: readUuid(status, "conversation_id"),
    state: status.oneOf("state", WORKTREE_STATES),
    pr_url: status.nullableStr("pr_url"),
    pr_number: status.nullableUint("pr_number"),
    created_at: status.str("created_at"),
    uncommitted: status.nullableUint("uncommitted"),
    unpushed: status.nullableUint("unpushed"),
    size_bytes: status.nullableUint("size_bytes"),
    ...(status.raw("size_approx") === true && { size_approx: true }),
    ...(status.raw("last_file_change") !== undefined && {
      last_file_change: status.str("last_file_change"),
    }),
  };
}

function readUntracked(value: unknown, path: string): UntrackedWorktree {
  const untracked = readExact(value, path, ["project_id", "path", "branch"]);

  return {
    project_id: readUuid(untracked, "project_id"),
    path: untracked.str("path"),
    branch: untracked.nullableStr("branch"),
  };
}

export function readWorktreeList(value: unknown): WorktreeList {
  const list = readExact(value, "worktrees", ["environment_id", "worktrees", "untracked"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    worktrees: list
      .list("worktrees")
      .map((item, index) => readStatus(item, `worktrees.worktrees[${index}]`)),
    untracked: list
      .list("untracked")
      .map((item, index) => readUntracked(item, `worktrees.untracked[${index}]`)),
  };
}

export function readKeepReason(value: unknown, path: string): KeepReason {
  const found = KEEP_REASONS.find((candidate) => candidate === value);

  return found ?? fail(path, `expected one of ${KEEP_REASONS.join(", ")}`);
}

/* keys: fields sharing the outcome's object */
export function readRemoval(
  value: unknown,
  path: string,
  keys: readonly string[],
): { reader: Reader; removal: WorktreeRemoval } {
  const outcome = readTag(value, path, "outcome");

  if (outcome === "removed") {
    const reader = readExact(value, path, [...keys, "worktree_id", "outcome"]);

    return { reader, removal: { worktree_id: readUuid(reader, "worktree_id"), outcome } };
  }

  if (outcome !== "kept") {
    return fail(`${path}.outcome`, "expected removed or kept");
  }

  const reader = readExact(value, path, [...keys, "worktree_id", "outcome", "reasons"]);
  const reasons = reader
    .list("reasons")
    .map((item, index) => readKeepReason(item, `${path}.reasons[${index}]`));

  return { reader, removal: { worktree_id: readUuid(reader, "worktree_id"), outcome, reasons } };
}

export function readRemoveWorktreeReply(value: unknown): RemoveWorktreeReply {
  const { reader, removal } = readRemoval(value, "remove_worktree", ["environment_id"]);

  return { environment_id: readUuid(reader, "environment_id"), ...removal };
}
