import { readAttachmentStatus, readNewAttachment } from "./attachment-contract.ts";
import { readBlock } from "./block-contract.ts";
import { readSubmitCommand } from "./command-contract.ts";
import { readEvent } from "./event-contract.ts";

/* steer and attachment fixtures */
export const ATTACHMENT_READERS: Record<string, (value: unknown) => unknown> = {
  "attachment-create.json": readNewAttachment,
  "attachment-event-accepted.json": readEvent,
  "block-user-attachments.json": (value) => readBlock(value, "block"),
  "block-user-steering.json": (value) => readBlock(value, "block"),
  "command-submit-attachments.json": readSubmitCommand,
  "command-submit-steer.json": readSubmitCommand,
  "reply-attachment-status.json": readAttachmentStatus,
};

export const ATTACHMENT_OPTIONAL: Record<string, readonly string[]> = {
  "attachment-create.json": ["width", "height", "thumbnail"],
  "attachment-event-accepted.json": ["attachments"],
  "block-user-attachments.json": ["attachments"],
  "command-submit-attachments.json": ["attachments", "images_as_files"],
  "environment.json": ["steer_harnesses", "machine_name"],
  "fingerprint-vector-attachments.json": ["attachments", "images_as_files"],
};
