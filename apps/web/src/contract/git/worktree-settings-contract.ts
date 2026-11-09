import { fail, readExact, readUuid } from "../contract-reader.ts";
import { MERGE_METHODS, type MergeMethod } from "./git-action-contract.ts";
import {
  CONVERSATION_MODES,
  type ConversationMode,
} from "../conversation/conversation-contract.ts";

export type WorktreeSettings = {
  environment_id: string;
  worktree_branch_prefix: string;
  worktrees_root: string | null;
  previous_roots: string[];
  cleanup_after_merge: boolean;
  /* null: the idle rule is off */
  idle_days: number | null;
};

/* absent keeps; empty resets; zero idle_days disables */
export type SetWorktreeSettings = {
  worktree_branch_prefix?: string;
  worktrees_root?: string;
  cleanup_after_merge?: boolean;
  idle_days?: number;
};

export type ProjectEnvCopy = { environment_id: string; project_id: string; paths: string[] };

export type SetProjectEnvCopy = { paths: string[] };

/* base null: the project's checked-out branch */
export type ProjectNewChats = {
  environment_id: string;
  project_id: string;
  start_in: ConversationMode;
  base: string | null;
};

export type SetProjectNewChats = { start_in: ConversationMode; base: string | null };

function readStrings(items: unknown[], path: string): string[] {
  return items.map((item, index) =>
    typeof item === "string" ? item : fail(`${path}[${index}]`, "expected string"),
  );
}

export function readWorktreeSettings(value: unknown): WorktreeSettings {
  const settings = readExact(value, "worktree_settings", [
    "environment_id",
    "worktree_branch_prefix",
    "worktrees_root",
    "previous_roots",
    "cleanup_after_merge",
    "idle_days",
  ]);

  return {
    environment_id: readUuid(settings, "environment_id"),
    worktree_branch_prefix: settings.str("worktree_branch_prefix"),
    worktrees_root: settings.nullableStr("worktrees_root"),
    previous_roots: readStrings(settings.list("previous_roots"), "previous_roots"),
    cleanup_after_merge: settings.bool("cleanup_after_merge"),
    idle_days: settings.nullableUint("idle_days"),
  };
}

export function readSetWorktreeSettings(value: unknown): SetWorktreeSettings {
  const body = readExact(
    value,
    "set_worktree_settings",
    [],
    ["worktree_branch_prefix", "worktrees_root", "cleanup_after_merge", "idle_days"],
  );
  const has = (key: string): boolean => body.raw(key) !== undefined;

  return {
    ...(has("worktree_branch_prefix") && {
      worktree_branch_prefix: body.str("worktree_branch_prefix"),
    }),
    ...(has("worktrees_root") && { worktrees_root: body.str("worktrees_root") }),
    ...(has("cleanup_after_merge") && { cleanup_after_merge: body.bool("cleanup_after_merge") }),
    ...(has("idle_days") && { idle_days: body.uint("idle_days") }),
  };
}

export function readProjectEnvCopy(value: unknown): ProjectEnvCopy {
  const copy = readExact(value, "env_copy", ["environment_id", "project_id", "paths"]);

  return {
    environment_id: readUuid(copy, "environment_id"),
    project_id: readUuid(copy, "project_id"),
    paths: readStrings(copy.list("paths"), "paths"),
  };
}

export function readSetProjectEnvCopy(value: unknown): SetProjectEnvCopy {
  const copy = readExact(value, "set_env_copy", ["paths"]);

  return { paths: readStrings(copy.list("paths"), "paths") };
}

export function readProjectNewChats(value: unknown): ProjectNewChats {
  const chats = readExact(value, "new_chats", ["environment_id", "project_id", "start_in", "base"]);

  return {
    environment_id: readUuid(chats, "environment_id"),
    project_id: readUuid(chats, "project_id"),
    start_in: chats.oneOf("start_in", CONVERSATION_MODES),
    base: chats.nullableStr("base"),
  };
}

export function readSetProjectNewChats(value: unknown): SetProjectNewChats {
  const chats = readExact(value, "set_new_chats", ["start_in", "base"]);

  return {
    start_in: chats.oneOf("start_in", CONVERSATION_MODES),
    base: chats.nullableStr("base"),
  };
}

/* null: remembered method, else repo default */
export type ProjectMergeMethod = {
  environment_id: string;
  project_id: string;
  method: MergeMethod | null;
};

export type SetProjectMergeMethod = { method: MergeMethod | null };

export function readProjectMergeMethod(value: unknown): ProjectMergeMethod {
  const fields = readExact(value, "project_merge_method", [
    "environment_id",
    "project_id",
    "method",
  ]);

  return {
    environment_id: readUuid(fields, "environment_id"),
    project_id: readUuid(fields, "project_id"),
    method: fields.nullableOneOf("method", MERGE_METHODS),
  };
}

export function readSetProjectMergeMethod(value: unknown): SetProjectMergeMethod {
  const fields = readExact(value, "set_project_merge_method", ["method"]);

  return { method: fields.nullableOneOf("method", MERGE_METHODS) };
}
