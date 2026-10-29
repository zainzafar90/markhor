import { readExact, readNullableUuid, readUuid } from "./contract-reader.ts";

export type ReusableWorktree = {
  worktree_id: string;
  branch: string;
  base_branch: string;
  path: string;
  title: string;
};

export type ReusableList = { environment_id: string; worktrees: ReusableWorktree[] };

export type RenameBranch = { branch: string };

/* a rename records a new worktree row, so the id changes */
export type BranchRenamedReply = { environment_id: string; worktree_id: string; branch: string };

/* the counts the person confirmed; a change since refuses */
export type ForceRemove = { uncommitted: number; unpushed: number; confirmation?: string };

export type ForceRemoveReply = {
  environment_id: string;
  worktree_id: string;
  recovery_ref: string;
};

export type MovedFolderReply = {
  environment_id: string;
  conversation_id: string;
  cwd: string;
  worktree_id: string | null;
};

/* journaled when a chat's folder changes */
export type FolderChanged = { previous_cwd: string; cwd: string; worktree_id: string | null };

export const SETUP_STAGES = ["copy_files", "script"] as const;

export type SetupStage = (typeof SETUP_STAGES)[number];

export const STAGE_STATUSES = [
  "pending",
  "running",
  "succeeded",
  "failed",
  "skipped",
  "cancelled",
] as const;

export type StageStatus = (typeof STAGE_STATUSES)[number];

export type SetupStep = { stage: SetupStage; status: StageStatus; detail: string | null };

/* run_id is the setup script's latest run, for cancel */
export type WorktreeSetup = {
  environment_id: string;
  conversation_id: string;
  steps: SetupStep[];
  run_id: string | null;
};

export function readReusableList(value: unknown): ReusableList {
  const list = readExact(value, "reusable", ["environment_id", "worktrees"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    worktrees: list.list("worktrees").map((item, index) => {
      const row = readExact(item, `reusable.worktrees[${index}]`, [
        "worktree_id",
        "branch",
        "base_branch",
        "path",
        "title",
      ]);

      return {
        worktree_id: readUuid(row, "worktree_id"),
        branch: row.str("branch"),
        base_branch: row.str("base_branch"),
        path: row.str("path"),
        title: row.str("title"),
      };
    }),
  };
}

export function readRenameBranch(value: unknown): RenameBranch {
  return { branch: readExact(value, "rename_branch", ["branch"]).str("branch") };
}

export function readBranchRenamedReply(value: unknown): BranchRenamedReply {
  const reply = readExact(value, "branch_renamed", ["environment_id", "worktree_id", "branch"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    worktree_id: readUuid(reply, "worktree_id"),
    branch: reply.str("branch"),
  };
}

export function readForceRemove(value: unknown): ForceRemove {
  const body = readExact(value, "force_remove", ["uncommitted", "unpushed"], ["confirmation"]);

  return {
    uncommitted: body.uint("uncommitted"),
    unpushed: body.uint("unpushed"),
    ...(body.raw("confirmation") !== undefined && { confirmation: body.str("confirmation") }),
  };
}

export function readForceRemoveReply(value: unknown): ForceRemoveReply {
  const reply = readExact(value, "force_removed", [
    "environment_id",
    "worktree_id",
    "recovery_ref",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    worktree_id: readUuid(reply, "worktree_id"),
    recovery_ref: reply.str("recovery_ref"),
  };
}

export function readMovedFolderReply(value: unknown): MovedFolderReply {
  const reply = readExact(value, "moved_folder", [
    "environment_id",
    "conversation_id",
    "cwd",
    "worktree_id",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    conversation_id: readUuid(reply, "conversation_id"),
    cwd: reply.str("cwd"),
    worktree_id: readNullableUuid(reply, "worktree_id"),
  };
}

export function readFolderChanged(value: unknown, path: string): FolderChanged {
  const change = readExact(value, path, ["previous_cwd", "cwd", "worktree_id"]);

  return {
    previous_cwd: change.str("previous_cwd"),
    cwd: change.str("cwd"),
    worktree_id: readNullableUuid(change, "worktree_id"),
  };
}

export function readWorktreeSetup(value: unknown): WorktreeSetup {
  const setup = readExact(value, "worktree_setup", [
    "environment_id",
    "conversation_id",
    "steps",
    "run_id",
  ]);

  return {
    environment_id: readUuid(setup, "environment_id"),
    conversation_id: readUuid(setup, "conversation_id"),
    steps: setup.list("steps").map((item, index) => {
      const step = readExact(item, `worktree_setup.steps[${index}]`, ["stage", "status", "detail"]);

      return {
        stage: step.oneOf("stage", SETUP_STAGES),
        status: step.oneOf("status", STAGE_STATUSES),
        detail: step.nullableStr("detail"),
      };
    }),
    run_id: readNullableUuid(setup, "run_id"),
  };
}
