import {
  readPaths,
  readRestoreFiles,
  readRestoreSelections,
  type RestoreFile,
  type RestoreSelection,
} from "./checkpoint-contract.ts";
import { fail, readExact, readTag, readUuid } from "../contract-reader.ts";

type ChatChoice = { state: "available" } | { state: "unavailable"; reason: string };

export type FilesChoice =
  | { state: "available"; files: RestoreFile[]; skipped: string[] }
  | { state: "unavailable"; reason: string; not_applicable?: true };

export type RewindPreview = {
  environment_id: string;
  run_id: string;
  ordinal: number;
  /* turns that fold away, this one included */
  turns: number;
  chat: ChatChoice;
  files: FilesChoice;
};

export type RewindRequest = {
  command_id: string;
  block_id: string;
  /* newest user message ordinal the client shows */
  expected: number;
  /* ticked paths to put back; absent: chat only */
  files?: RestoreSelection[];
};

export function readRewindPreviewRequest(value: unknown): { block_id: string } {
  return { block_id: readExact(value, "rewind_preview_request", ["block_id"]).str("block_id") };
}

function readChat(value: unknown, path: string): ChatChoice {
  const tag = readTag(value, path, "state");

  if (tag === "available") {
    readExact(value, path, ["state"]);

    return { state: "available" };
  }

  if (tag === "unavailable") {
    return {
      state: "unavailable",
      reason: readExact(value, path, ["state", "reason"]).str("reason"),
    };
  }

  return fail(`${path}.state`, `unknown state "${tag}"`);
}

function readFiles(value: unknown, path: string): FilesChoice {
  const tag = readTag(value, path, "state");

  if (tag === "unavailable") {
    const read = readExact(value, path, ["state", "reason"], ["not_applicable"]);
    const unavailable = { state: "unavailable", reason: read.str("reason") } as const;

    return read.raw("not_applicable") === true
      ? { ...unavailable, not_applicable: true }
      : unavailable;
  }

  if (tag !== "available") {
    return fail(`${path}.state`, `unknown state "${tag}"`);
  }

  const full = readExact(value, path, ["state", "files", "skipped"]);

  return {
    state: "available",
    files: readRestoreFiles(full.list("files"), `${path}.files`),
    skipped: readPaths(full.list("skipped"), `${path}.skipped`),
  };
}

export function readRewindPreview(value: unknown): RewindPreview {
  const preview = readExact(value, "rewind_preview", [
    "environment_id",
    "run_id",
    "ordinal",
    "turns",
    "chat",
    "files",
  ]);

  return {
    environment_id: readUuid(preview, "environment_id"),
    run_id: readUuid(preview, "run_id"),
    ordinal: preview.uint("ordinal"),
    turns: preview.uint("turns"),
    chat: readChat(preview.raw("chat"), "rewind_preview.chat"),
    files: readFiles(preview.raw("files"), "rewind_preview.files"),
  };
}

export function readRewindRequest(value: unknown): RewindRequest {
  const request = readExact(
    value,
    "rewind_request",
    ["command_id", "block_id", "expected"],
    ["files"],
  );
  const files = request.raw("files") === undefined ? undefined : request.list("files");

  return {
    command_id: readUuid(request, "command_id"),
    block_id: request.str("block_id"),
    expected: request.uint("expected"),
    ...(files !== undefined && { files: readRestoreSelections(files, "rewind_request.files") }),
  };
}
