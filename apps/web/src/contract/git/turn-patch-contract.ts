import { readExact, readUuid } from "../contract-reader.ts";
import {
  DIFF_FILE_STATUSES,
  readPatch,
  type DiffFileStatus,
  type DiffPatch,
} from "./git-contract.ts";

/* a listed file; its patch loads on demand */
export type TurnFile = {
  path: string;
  old_path: string | null;
  status: DiffFileStatus;
  additions: number | null;
  deletions: number | null;
  binary: boolean;
  too_large: boolean;
  /* exact name bytes in hex; only when the name is not utf-8 */
  path_hex?: string;
  old_path_hex?: string;
};

export type TurnPatchReply = {
  environment_id: string;
  conversation_id: string;
  path: string;
  patch: DiffPatch;
};

export function readTurnFile(value: unknown, path: string): TurnFile {
  const file = readExact(
    value,
    path,
    ["path", "old_path", "status", "additions", "deletions", "binary", "too_large"],
    ["path_hex", "old_path_hex"],
  );

  return {
    path: file.str("path"),
    old_path: file.nullableStr("old_path"),
    status: file.oneOf("status", DIFF_FILE_STATUSES),
    additions: file.nullableUint("additions"),
    deletions: file.nullableUint("deletions"),
    binary: file.bool("binary"),
    too_large: file.bool("too_large"),
    ...(file.raw("path_hex") !== undefined && { path_hex: file.str("path_hex") }),
    ...(file.raw("old_path_hex") !== undefined && { old_path_hex: file.str("old_path_hex") }),
  };
}

export function readTurnPatchReply(value: unknown): TurnPatchReply {
  const reply = readExact(value, "turn_patch", [
    "environment_id",
    "conversation_id",
    "path",
    "patch",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    conversation_id: readUuid(reply, "conversation_id"),
    path: reply.str("path"),
    patch: readPatch(reply.raw("patch"), "turn_patch.patch"),
  };
}
