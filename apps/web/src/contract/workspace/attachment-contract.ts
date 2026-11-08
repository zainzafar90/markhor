import { fail, readExact, readUuid, readUuidItem, type Reader } from "../contract-reader.ts";

/* mirrors crates/contract/src/attachment.rs */
export const MAX_FILES_PER_MESSAGE = 20;
export const MAX_IMAGE_BYTES = 10 * 1024 * 1024;
export const MAX_FILE_BYTES = 25 * 1024 * 1024;
export const MAX_MESSAGE_BYTES = 50 * 1024 * 1024;
export const MAX_THUMBNAIL_BYTES = 30 * 1024;
export const MAX_CHUNK_BYTES = 4 * 1024 * 1024;
export const MAX_NAME_CHARS = 255;

const ATTACHMENT_KINDS = ["image", "file"] as const;

export type AttachmentKind = (typeof ATTACHMENT_KINDS)[number];

const UPLOAD_STATES = ["uploading", "ready", "claimed"] as const;

export type UploadState = (typeof UPLOAD_STATES)[number];

export type AttachmentRef = {
  attachment_id: string;
  name: string;
  mime: string;
  kind: AttachmentKind;
  size: number;
  width: number | null;
  height: number | null;
  thumbnail: boolean;
  /* image sent as a plain file */
  as_file?: boolean;
};

export type NewAttachment = {
  attachment_id: string;
  name: string;
  mime: string;
  kind: AttachmentKind;
  size: number;
  width?: number;
  height?: number;
  /* base64 JPEG, PNG or WebP */
  thumbnail?: string;
};

/* the chat that will send the copy; none keeps the owner */
export type CopyAttachment = { conversation_id?: string };

export type AttachmentStatus = {
  environment_id: string;
  attachment: AttachmentRef;
  received: number;
  state: UploadState;
};

const REF_KEYS = ["attachment_id", "name", "mime", "kind", "size", "width", "height", "thumbnail"];

export function readAttachmentRef(value: unknown, path: string): AttachmentRef {
  const ref = readExact(value, path, REF_KEYS, ["as_file"]);

  return {
    attachment_id: readUuid(ref, "attachment_id"),
    name: ref.str("name"),
    mime: ref.str("mime"),
    kind: ref.oneOf("kind", ATTACHMENT_KINDS),
    size: ref.uint("size"),
    width: ref.nullableUint("width"),
    height: ref.nullableUint("height"),
    thumbnail: ref.bool("thumbnail"),
    ...(readOptionalFlag(ref, "as_file") && { as_file: true }),
  };
}

/* key omitted when the list is empty */
export function readOptionalRefs(reader: Reader, key: string): AttachmentRef[] {
  if (reader.raw(key) === undefined) {
    return [];
  }

  return reader
    .list(key)
    .map((item, index) => readAttachmentRef(item, `${reader.path}.${key}[${index}]`));
}

export function readOptionalIds(reader: Reader, key: string): string[] {
  if (reader.raw(key) === undefined) {
    return [];
  }

  return reader
    .list(key)
    .map((item, index) => readUuidItem(item, `${reader.path}.${key}[${index}]`));
}

export function readOptionalFlag(reader: Reader, key: string): boolean {
  return reader.raw(key) === undefined ? false : reader.bool(key);
}

function optionalUint(reader: Reader, key: string): number | undefined {
  return reader.raw(key) === undefined || reader.raw(key) === null ? undefined : reader.uint(key);
}

export function readNewAttachment(value: unknown): NewAttachment {
  const body = readExact(
    value,
    "attachment",
    ["attachment_id", "name", "mime", "kind", "size"],
    ["width", "height", "thumbnail"],
  );
  const thumbnail = body.raw("thumbnail");

  if (thumbnail !== undefined && typeof thumbnail !== "string") {
    return fail("attachment.thumbnail", "expected base64 string");
  }

  return {
    attachment_id: readUuid(body, "attachment_id"),
    name: body.str("name"),
    mime: body.str("mime"),
    kind: body.oneOf("kind", ATTACHMENT_KINDS),
    size: body.uint("size"),
    width: optionalUint(body, "width"),
    height: optionalUint(body, "height"),
    thumbnail,
  };
}

export function readCopyAttachment(value: unknown): CopyAttachment {
  const body = readExact(value, "copy_attachment", [], ["conversation_id"]);

  return body.raw("conversation_id") === undefined
    ? {}
    : { conversation_id: readUuid(body, "conversation_id") };
}

export function readAttachmentStatus(value: unknown): AttachmentStatus {
  const status = readExact(value, "status", ["environment_id", "attachment", "received", "state"]);

  return {
    environment_id: readUuid(status, "environment_id"),
    attachment: readAttachmentRef(status.raw("attachment"), "status.attachment"),
    received: status.uint("received"),
    state: status.oneOf("state", UPLOAD_STATES),
  };
}
