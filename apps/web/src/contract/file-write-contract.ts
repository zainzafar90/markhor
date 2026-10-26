import { readExact, readUuid } from "./contract-reader.ts";
import { readFileHash } from "./folder-files-contract.ts";

/* stale hash is file_conflict unless confirmed */
export type FileWriteRequest = {
  path: string;
  text: string;
  expected_hash: string;
  overwrite_confirmed: boolean;
};

export type FileWriteReply = {
  environment_id: string;
  path: string;
  hash: string;
  size: number;
};

export type FileSaved = { path: string; hash: string; size: number };

export function readFileWriteRequest(value: unknown): FileWriteRequest {
  const request = readExact(
    value,
    "file_write",
    ["path", "text", "expected_hash"],
    ["overwrite_confirmed"],
  );

  return {
    path: request.str("path"),
    text: request.str("text"),
    expected_hash: readFileHash(request.str("expected_hash"), "file_write.expected_hash"),
    overwrite_confirmed:
      request.raw("overwrite_confirmed") === undefined
        ? false
        : request.bool("overwrite_confirmed"),
  };
}

export function readFileWriteReply(value: unknown): FileWriteReply {
  const reply = readExact(value, "file_write_reply", ["environment_id", "path", "hash", "size"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    path: reply.str("path"),
    hash: readFileHash(reply.str("hash"), "file_write_reply.hash"),
    size: reply.uint("size"),
  };
}

export function readFileSaved(value: unknown, path: string): FileSaved {
  const saved = readExact(value, path, ["path", "hash", "size"]);

  return {
    path: saved.str("path"),
    hash: readFileHash(saved.str("hash"), `${path}.hash`),
    size: saved.uint("size"),
  };
}

export type FileEditsSettings = { enabled: boolean };

export type FileEditsReply = { environment_id: string; enabled: boolean };

export function readFileEditsSettings(value: unknown): FileEditsSettings {
  return { enabled: readExact(value, "file_edits", ["enabled"]).bool("enabled") };
}

export function readFileEditsReply(value: unknown): FileEditsReply {
  const reply = readExact(value, "file_edits_reply", ["environment_id", "enabled"]);

  return { environment_id: readUuid(reply, "environment_id"), enabled: reply.bool("enabled") };
}
