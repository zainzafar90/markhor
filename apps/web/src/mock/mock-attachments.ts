import type { ApiResult } from "../api/api-result.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { AttachmentApi } from "../attachments/attachment-api.ts";
import { IMAGE_MIMES } from "../attachments/attachment-kind.ts";
import { checkLimits } from "../attachments/attachment-limits.ts";
import {
  MAX_CHUNK_BYTES,
  type AttachmentRef,
  type AttachmentStatus,
  type NewAttachment,
} from "../contract/workspace/attachment-contract.ts";
import type { MockJournal, MockUpload } from "./mock-journal.ts";
import { ok, rejection, type RunAsync } from "./mock-reply.ts";
import { sniffImage } from "./mock-sniff.ts";

function statusOf(journal: MockJournal, upload: MockUpload): ApiResult<AttachmentStatus> {
  const { ref, received, state } = upload;

  return ok(200, { environment_id: journal.environmentId, attachment: ref, received, state });
}

function decode(base64: string): Blob {
  return new Blob([Uint8Array.from(atob(base64), (char) => char.charCodeAt(0))], {
    type: "image/jpeg",
  });
}

function create(journal: MockJournal, conversationId: string, body: NewAttachment) {
  const existing = journal.uploads.get(body.attachment_id);

  if (existing) {
    return statusOf(journal, existing);
  }

  const limit = checkLimits(body, []);
  const badImage = body.kind === "image" && !IMAGE_MIMES.some((mime) => mime === body.mime);

  if (!journal.conversations.has(conversationId)) {
    return rejection(journal, "not_found", "unknown conversation");
  }

  if (!limit.ok || badImage) {
    return rejection(
      journal,
      "invalid",
      limit.ok ? "images must be PNG, JPEG, GIF or WebP" : limit.reason,
    );
  }

  const upload: MockUpload = {
    conversationId,
    ref: {
      attachment_id: body.attachment_id,
      name: body.name,
      mime: body.mime,
      kind: body.kind,
      size: body.size,
      width: body.width ?? null,
      height: body.height ?? null,
      thumbnail: body.thumbnail !== undefined,
    },
    parts: [],
    received: 0,
    state: "uploading",
    thumbnail: body.thumbnail === undefined ? null : decode(body.thumbnail),
  };

  journal.uploads.set(body.attachment_id, upload);
  return statusOf(journal, upload);
}

/* the server sniffs image bytes before ready */
async function putChunk(journal: MockJournal, id: string, offset: number, chunk: Blob) {
  const upload = journal.uploads.get(id);
  const end = offset + chunk.size;

  if (!upload) {
    return rejection(journal, "not_found", "unknown attachment");
  }

  if (chunk.size === 0 || chunk.size > MAX_CHUNK_BYTES || end > upload.ref.size) {
    return rejection(journal, "invalid", `chunk ${offset}..${end} does not fit`);
  }

  if (upload.state !== "uploading" || end <= upload.received) {
    return statusOf(journal, upload);
  }

  if (offset !== upload.received) {
    return rejection(journal, "invalid", `upload resumes at byte ${upload.received}`);
  }

  upload.parts.push(chunk);
  upload.received = end;

  if (end < upload.ref.size) {
    return statusOf(journal, upload);
  }

  const sniffed = upload.ref.kind === "image" ? await sniffImage(new Blob(upload.parts)) : null;

  if (upload.ref.kind === "image" && sniffed === null) {
    journal.uploads.delete(id);
    return rejection(
      journal,
      "invalid",
      `${upload.ref.name} is not a PNG, JPEG, GIF or WebP image`,
    );
  }

  upload.ref = { ...upload.ref, mime: sniffed ?? upload.ref.mime };
  upload.state = "ready";
  return statusOf(journal, upload);
}

function copyUpload(journal: MockJournal, id: string, conversationId: string) {
  const source = journal.uploads.get(id);

  if (source === undefined || source.state === "uploading") {
    return rejection(journal, "not_found", "attachment not found");
  }

  const copy: MockUpload = {
    ...source,
    conversationId,
    ref: { ...source.ref, attachment_id: uuidV7() },
    state: "ready",
  };

  journal.uploads.set(copy.ref.attachment_id, copy);
  return statusOf(journal, copy);
}

export function claimMockAttachments(
  journal: MockJournal,
  conversationId: string,
  ids: readonly string[],
): { ok: true; refs: AttachmentRef[] } | { ok: false; message: string } {
  const uploads = ids.flatMap((id) => journal.uploads.get(id) ?? []);
  const usable = uploads.filter(
    (upload) => upload.conversationId === conversationId && upload.state === "ready",
  );

  if (usable.length !== ids.length) {
    return { ok: false, message: "an attachment is not an uploaded file of this chat" };
  }

  usable.forEach((upload) => {
    upload.state = "claimed";
  });

  return { ok: true, refs: usable.map((upload) => upload.ref) };
}

export function mockAttachmentApi(
  journal: MockJournal,
  read: RunAsync,
  write: RunAsync,
): AttachmentApi {
  const find = (id: string) => journal.uploads.get(id);

  return {
    createAttachment: (conversationId, body) => write(() => create(journal, conversationId, body)),
    attachmentStatus: (id) =>
      read(() => {
        const upload = find(id);

        return upload
          ? statusOf(journal, upload)
          : rejection(journal, "not_found", "unknown attachment");
      }),
    putAttachmentChunk: (id, offset, chunk) => write(() => putChunk(journal, id, offset, chunk)),
    copyAttachment: (id, chat) => write(() => copyUpload(journal, id, chat)),
    removeAttachment: (id) =>
      write(() => {
        if (find(id)?.state === "claimed") {
          return rejection(journal, "invalid", "a sent attachment stays with its message");
        }

        journal.uploads.delete(id);
        return ok(200, { environment_id: journal.environmentId });
      }),
    attachmentBytes: (id, which) =>
      read(() => {
        const upload = find(id);
        const bytes =
          which === "thumbnail"
            ? upload?.thumbnail
            : upload && new Blob(upload.parts, { type: upload.ref.mime });

        return bytes ? ok(200, bytes) : rejection(journal, "not_found", "no such attachment bytes");
      }),
  };
}
