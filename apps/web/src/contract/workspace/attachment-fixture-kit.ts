import {
  readAttachmentStatus,
  readCopyAttachment,
  readNewAttachment,
} from "./attachment-contract.ts";
import { readBlock } from "../run/block-contract.ts";
import { readSubmitCommand } from "../run/command-contract.ts";
import { readEvent } from "../run/event-contract.ts";

/* steer and attachment fixtures */
export const ATTACHMENT_READERS: Record<string, (value: unknown) => unknown> = {
  "attachment-copy.json": readCopyAttachment,
  "attachment-create.json": readNewAttachment,
  "attachment-event-accepted.json": readEvent,
  "block-user-attachments.json": (value) => readBlock(value, "block"),
  "block-user-steering.json": (value) => readBlock(value, "block"),
  "command-submit-attachments.json": readSubmitCommand,
  "command-submit-steer.json": readSubmitCommand,
  "reply-attachment-status.json": readAttachmentStatus,
};

export const ATTACHMENT_OPTIONAL: Record<string, readonly string[]> = {
  "attachment-copy.json": ["conversation_id"],
  "attachment-create.json": ["width", "height", "thumbnail"],
  "attachment-event-accepted.json": ["attachments"],
  "block-user-attachments.json": ["attachments", "as_file"],
  "command-submit-attachments.json": ["attachments", "images_as_files"],
  "environment.json": ["steer_harnesses", "reference_harnesses", "machine_name", "home_dir"],
  "fingerprint-vector-attachments.json": ["attachments", "images_as_files"],
};
