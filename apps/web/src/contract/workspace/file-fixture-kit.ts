import { readEvent } from "../run/event-contract.ts";
import { readFileImage } from "./file-image-contract.ts";
import { readExact, readOptionalFlag } from "../contract-reader.ts";
import {
  readFileEditsReply,
  readFileWriteReply,
  type FileEditsSettings,
  type FileWriteRequest,
} from "./file-write-contract.ts";
import { readFileHash, readFileText, readFolderFiles } from "./folder-files-contract.ts";

/* a client only sends these; tests read the fixtures */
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
    overwrite_confirmed: readOptionalFlag(request, "overwrite_confirmed"),
  };
}

export function readFileEditsSettings(value: unknown): FileEditsSettings {
  return { enabled: readExact(value, "file_edits", ["enabled"]).bool("enabled") };
}

export const FILE_READERS: Record<string, (value: unknown) => unknown> = {
  "file-text.json": readFileText,
  "file-text-editable.json": readFileText,
  "file-text-crlf-bom-reference.json": readFileText,
  "folder-files.json": readFolderFiles,
  "folder-files-reference.json": readFolderFiles,
  "reply-file-image.json": readFileImage,
  "file-write-request.json": readFileWriteRequest,
  "file-write-request-overwrite.json": readFileWriteRequest,
  "reply-file-write.json": readFileWriteReply,
  "file-edits-settings.json": readFileEditsSettings,
  "reply-file-edits.json": readFileEditsReply,
  "event-file-saved.json": readEvent,
};

/* fields the contract lets a client omit */
export const FILE_OPTIONAL: Record<string, readonly string[]> = {
  "file-write-request.json": ["overwrite_confirmed"],
  "file-write-request-overwrite.json": ["overwrite_confirmed"],
};
