import { chatPath, json, type BlobCall, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  readAttachmentStatus,
  type AttachmentStatus,
  type NewAttachment,
} from "../contract/workspace/attachment-contract.ts";
import { readOkReply, type OkReply } from "../contract/conversation/reply-contract.ts";
import type { TileState } from "./attachment-tile.ts";

type AttachmentBytes = "content" | "thumbnail";

export type AttachmentApi = {
  createAttachment(
    conversationId: string,
    body: NewAttachment,
  ): Promise<ApiResult<AttachmentStatus>>;
  attachmentStatus(attachmentId: string): Promise<ApiResult<AttachmentStatus>>;
  putAttachmentChunk(
    attachmentId: string,
    offset: number,
    chunk: Blob,
  ): Promise<ApiResult<AttachmentStatus>>;
  /* a new id for a sent file, claimable in that chat */
  copyAttachment(attachmentId: string, conversationId: string): Promise<ApiResult<AttachmentStatus>>;
  removeAttachment(attachmentId: string): Promise<ApiResult<OkReply>>;
  /* needs the bearer header; never a bare URL */
  attachmentBytes(attachmentId: string, which: AttachmentBytes): Promise<ApiResult<Blob>>;
};

const CHUNK_TIMEOUT_MS = 60_000;

function path(attachmentId: string, rest = ""): string {
  return `/v1/attachments/${encodeURIComponent(attachmentId)}${rest}`;
}

export function createHttpAttachmentApi(call: HttpCall, blob: BlobCall): AttachmentApi {
  const status = json(readAttachmentStatus);

  return {
    createAttachment: (conversationId, body) =>
      call("POST", chatPath(conversationId, "attachments"), status, body),
    attachmentStatus: (attachmentId) => call("GET", path(attachmentId), status),
    putAttachmentChunk: (attachmentId, offset, chunk) =>
      call(
        "PUT",
        path(attachmentId, `/content?${new URLSearchParams({ offset: String(offset) })}`),
        status,
        chunk,
        CHUNK_TIMEOUT_MS,
      ),
    copyAttachment: (attachmentId, conversationId) =>
      call("POST", path(attachmentId, "/copy"), status, { conversation_id: conversationId }),
    removeAttachment: (attachmentId) =>
      call("POST", path(attachmentId, "/remove"), json(readOkReply), {}),
    attachmentBytes: (attachmentId, which) => blob(path(attachmentId, `/${which}`)),
  };
}

/* B19: a removed tile deletes its upload */
export async function removeUnsent(
  api: Pick<AttachmentApi, "removeAttachment">,
  attachmentId: string,
  state: TileState,
): Promise<void> {
  if (state.kind === "refused") {
    return;
  }

  const result = await api.removeAttachment(attachmentId);
  const gone = result.kind === "rejected" && result.status === 404;

  if (result.kind !== "ok" && !gone) {
    console.warn("markhor: staged upload not removed", { attachmentId, result: result.kind });
  }
}
