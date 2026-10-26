import { readEvent } from "./event-contract.ts";
import { readFileImage } from "./file-image-contract.ts";
import {
  readFileEditsReply,
  readFileEditsSettings,
  readFileWriteReply,
  readFileWriteRequest,
} from "./file-write-contract.ts";
import { readFileText, readFolderFiles } from "./folder-files-contract.ts";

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
