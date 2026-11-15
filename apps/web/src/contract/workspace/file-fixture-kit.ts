import { readMediaLink } from "../../media/media-link-contract.ts";
import { readEvent } from "../run/event-contract.ts";
import { readFileImage } from "./file-image-contract.ts";
import { readExact, readOptionalFlag } from "../contract-reader.ts";
import {
  readFileEditsReply,
  readFileRenameReply,
  readFileWriteReply,
  type FileCreateRequest,
  type FileEditsSettings,
  type FileRenameRequest,
  type FileWriteRequest,
} from "./file-write-contract.ts";
import { readFileHash, readFileText, readFolderFiles } from "./folder-files-contract.ts";
import {
  readPageLink,
  readPageOpenRequest,
  readPageRenewReply,
} from "../page/page-link-contract.ts";

/* client only sends these; tests read fixtures */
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

function readFileCreateRequest(value: unknown): FileCreateRequest {
  return { path: readExact(value, "file_create", ["path"]).str("path") };
}

function readFileRenameRequest(value: unknown): FileRenameRequest {
  const request = readExact(value, "file_rename", ["from", "to"]);

  return { from: request.str("from"), to: request.str("to") };
}

function readFileEditsSettings(value: unknown): FileEditsSettings {
  return { enabled: readExact(value, "file_edits", ["enabled"]).bool("enabled") };
}

export const FILE_READERS: Record<string, (value: unknown) => unknown> = {
  "file-text.json": readFileText,
  "file-text-editable.json": readFileText,
  "file-text-last-writer.json": readFileText,
  "file-text-crlf-bom-reference.json": readFileText,
  "folder-files.json": readFolderFiles,
  "folder-files-reference.json": readFolderFiles,
  "folder-files-links.json": readFolderFiles,
  "folder-files-changed.json": readFolderFiles,
  "reply-file-image.json": readFileImage,
  "reply-media-link.json": readMediaLink,
  "page-open-request.json": readPageOpenRequest,
  "reply-page-open.json": readPageLink,
  "reply-page-renew.json": readPageRenewReply,
  "file-write-request.json": readFileWriteRequest,
  "file-write-request-overwrite.json": readFileWriteRequest,
  "reply-file-write.json": readFileWriteReply,
  "file-create-request.json": readFileCreateRequest,
  "file-rename-request.json": readFileRenameRequest,
  "reply-file-rename.json": readFileRenameReply,
  "file-edits-settings.json": readFileEditsSettings,
  "reply-file-edits.json": readFileEditsReply,
  "event-file-saved.json": readEvent,
};

/* fields the contract lets a client omit */
export const FILE_OPTIONAL: Record<string, readonly string[]> = {
  "file-text-editable.json": ["last_writer"],
  "file-text-last-writer.json": ["last_writer"],
  "folder-files-links.json": ["links"],
  "folder-files-changed.json": ["changed"],
  "file-write-request.json": ["overwrite_confirmed"],
  "file-write-request-overwrite.json": ["overwrite_confirmed"],
};
