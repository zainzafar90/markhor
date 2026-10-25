import { fail, readExact, readUuid } from "./contract-reader.ts";

const KINDS = ["start", "end"] as const;
const STATUSES = ["ready", "partial", "missing", "error", "dropped"] as const;
const REASONS = ["not_git", "no_project", "timed_out", "too_big", "failed"] as const;

export type CheckpointFacts = {
  kind: (typeof KINDS)[number];
  status: (typeof STATUSES)[number];
  reason: (typeof REASONS)[number] | null;
  tree_id: string | null;
  head: string | null;
  skipped: number;
  files: number;
  added: number;
  deleted: number;
  standin: boolean;
};

export function readCheckpointCaptured(value: unknown, path: string): CheckpointFacts {
  const data = readExact(value, path, [
    "kind",
    "status",
    "reason",
    "tree_id",
    "head",
    "skipped",
    "files",
    "added",
    "deleted",
    "standin",
  ]);

  return {
    kind: data.oneOf("kind", KINDS),
    status: data.oneOf("status", STATUSES),
    reason: data.nullableOneOf("reason", REASONS),
    tree_id: data.nullableStr("tree_id"),
    head: data.nullableStr("head"),
    skipped: data.uint("skipped"),
    files: data.uint("files"),
    added: data.uint("added"),
    deleted: data.uint("deleted"),
    standin: data.bool("standin"),
  };
}

const ACTIONS = ["write", "delete"] as const;
const STATES = ["clean", "changed_since", "unavailable"] as const;

export type RestoreFile = {
  path: string;
  identity: string;
  action: (typeof ACTIONS)[number];
  state: (typeof STATES)[number];
};

export type RestoreSelection = Pick<RestoreFile, "path" | "identity">;

export type RestorePreview = {
  environment_id: string;
  files: RestoreFile[];
  skipped: string[];
};

export type RestoreDone = { environment_id: string; restore_id: string; restored: number };

export function readRestorePreviewRequest(value: unknown): { run_id: string } {
  const request = readExact(value, "restore_preview_request", ["run_id"]);

  return { run_id: readUuid(request, "run_id") };
}

export function readRestoreRequest(value: unknown): {
  request_id: string;
  run_id: string;
  paths: RestoreSelection[];
} {
  const request = readExact(value, "restore_request", ["request_id", "run_id", "paths"]);

  return {
    request_id: readUuid(request, "request_id"),
    run_id: readUuid(request, "run_id"),
    paths: readRestoreSelections(request.list("paths"), "restore_request.paths"),
  };
}

export function readRestoreFiles(items: unknown[], path: string): RestoreFile[] {
  return items.map((item, index) => {
    const file = readExact(item, `${path}[${index}]`, ["path", "identity", "action", "state"]);

    return {
      path: file.str("path"),
      identity: file.str("identity"),
      action: file.oneOf("action", ACTIONS),
      state: file.oneOf("state", STATES),
    };
  });
}

export function readRestoreSelections(items: unknown[], path: string): RestoreSelection[] {
  return items.map((item, index) => {
    const file = readExact(item, `${path}[${index}]`, ["path", "identity"]);

    return { path: file.str("path"), identity: file.str("identity") };
  });
}

export function readRestorePreview(value: unknown): RestorePreview {
  const reply = readExact(value, "restore_preview", ["environment_id", "files", "skipped"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    files: readRestoreFiles(reply.list("files"), "restore_preview.files"),
    skipped: readPaths(reply.list("skipped"), "restore_preview.skipped"),
  };
}

export function readRestoreDone(value: unknown): RestoreDone {
  const reply = readExact(value, "restore_done", ["environment_id", "restore_id", "restored"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    restore_id: readUuid(reply, "restore_id"),
    restored: reply.uint("restored"),
  };
}

export function readPaths(items: unknown[], path: string): string[] {
  return items.map((item, index) => {
    if (typeof item !== "string") {
      return fail(`${path}[${index}]`, "expected string");
    }

    return item;
  });
}
