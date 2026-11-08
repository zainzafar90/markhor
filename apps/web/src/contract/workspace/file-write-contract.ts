import { readExact, readUuid } from "../contract-reader.ts";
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

/* an empty file; the reply is a FileWriteReply */
export type FileCreateRequest = { path: string };

/* one file; never replaces the target */
export type FileRenameRequest = { from: string; to: string };

export type FileRenameReply = { environment_id: string; from: string; to: string };

export function readFileRenameReply(value: unknown): FileRenameReply {
  const reply = readExact(value, "file_rename_reply", ["environment_id", "from", "to"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    from: reply.str("from"),
    to: reply.str("to"),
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

export function readFileEditsReply(value: unknown): FileEditsReply {
  const reply = readExact(value, "file_edits_reply", ["environment_id", "enabled"]);

  return { environment_id: readUuid(reply, "environment_id"), enabled: reply.bool("enabled") };
}
