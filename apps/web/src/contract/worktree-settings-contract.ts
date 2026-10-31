import { fail, readExact, readNullableUuid, readUuid, readUuidItem } from "./contract-reader.ts";
import { CONVERSATION_MODES, type ConversationMode } from "./conversation-contract.ts";
import { readKeepReason, type KeepReason } from "./worktree-contract.ts";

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

export const CLEANUP_REASONS = ["merged", "idle"] as const;

export type CleanupReason = (typeof CLEANUP_REASONS)[number];

export type CleanupRequest = { dry_run: boolean; project_id?: string; ids?: string[] };

export type CleanupRemoved = {
  worktree_id: string;
  branch: string;
  path: string;
  reason: CleanupReason;
  size_bytes: number | null;
};

export type CleanupKept = { worktree_id: string; branch: string; reasons: KeepReason[] };

export type CleanupSkipped = { worktree_id: string; reason: string };

/* dry run: removed lists what would go */
export type CleanupReport = {
  environment_id: string;
  dry_run: boolean;
  removed: CleanupRemoved[];
  kept: CleanupKept[];
  skipped?: CleanupSkipped[];
};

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

export function readCleanupRequest(value: unknown): CleanupRequest {
  const request = readExact(value, "cleanup_request", ["dry_run"], ["project_id", "ids"]);
  const project =
    request.raw("project_id") === undefined ? null : readNullableUuid(request, "project_id");

  return {
    dry_run: request.bool("dry_run"),
    ...(project !== null && { project_id: project }),
    ...(request.raw("ids") !== undefined && {
      ids: request.list("ids").map((id, index) => readUuidItem(id, `ids[${index}]`)),
    }),
  };
}

export function readCleanupReport(value: unknown): CleanupReport {
  const report = readExact(
    value,
    "cleanup_report",
    ["environment_id", "dry_run", "removed", "kept"],
    ["skipped"],
  );

  return {
    environment_id: readUuid(report, "environment_id"),
    dry_run: report.bool("dry_run"),
    removed: report.list("removed").map((item, index) => {
      const row = readExact(item, `removed[${index}]`, [
        "worktree_id",
        "branch",
        "path",
        "reason",
        "size_bytes",
      ]);

      return {
        worktree_id: readUuid(row, "worktree_id"),
        branch: row.str("branch"),
        path: row.str("path"),
        reason: row.oneOf("reason", CLEANUP_REASONS),
        size_bytes: row.nullableUint("size_bytes"),
      };
    }),
    ...(report.raw("skipped") !== undefined && {
      skipped: report.list("skipped").map((item, index) => {
        const row = readExact(item, `skipped[${index}]`, ["worktree_id", "reason"]);

        return { worktree_id: readUuid(row, "worktree_id"), reason: row.str("reason") };
      }),
    }),
    kept: report.list("kept").map((item, index) => {
      const row = readExact(item, `kept[${index}]`, ["worktree_id", "branch", "reasons"]);

      return {
        worktree_id: readUuid(row, "worktree_id"),
        branch: row.str("branch"),
        reasons: row
          .list("reasons")
          .map((reason, at) => readKeepReason(reason, `kept[${index}].reasons[${at}]`)),
      };
    }),
  };
}
