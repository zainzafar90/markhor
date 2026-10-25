import type { ApiResult } from "../api/zenro-api.ts";
import type { AttachmentStatus, NewAttachment } from "../contract/attachment-contract.ts";
import { ENVIRONMENT, rejected, UNKNOWN } from "../send/send-test-kit.ts";
import type { AttachmentApi } from "./attachment-api.ts";

export type Fault = "unknown" | "lost_reply" | "rewound" | "refused" | "bad_image";

/* an in-memory upload server for tests */
export function fakeUploads(faults: Array<Fault | undefined> = []) {
  const log: string[] = [];
  let row: { body: NewAttachment; received: number } | null = null;

  function status(): ApiResult<AttachmentStatus> {
    if (row === null) {
      return rejected(404, "not_found");
    }

    const { body, received } = row;

    return {
      kind: "ok",
      status: 200,
      value: {
        environment_id: ENVIRONMENT,
        attachment: {
          attachment_id: body.attachment_id,
          name: body.name,
          mime: body.mime,
          kind: body.kind,
          size: body.size,
          width: body.width ?? null,
          height: body.height ?? null,
          thumbnail: body.thumbnail !== undefined,
        },
        received,
        state: received === body.size ? "ready" : "uploading",
      },
    };
  }

  const api: Pick<AttachmentApi, "createAttachment" | "attachmentStatus" | "putAttachmentChunk"> = {
    async createAttachment(_conversationId, body) {
      log.push("create");
      row ??= { body, received: 0 };
      return status();
    },
    async attachmentStatus() {
      log.push("status");
      return status();
    },
    async putAttachmentChunk(_id, offset, chunk) {
      const fault = faults.shift();

      log.push(`put:${offset}:${chunk.size}`);

      if (fault === "unknown" || row === null) {
        return UNKNOWN;
      }

      if (fault === "rewound") {
        row.received = 0;
      }

      if (fault === "refused" || offset !== row.received) {
        return rejected(400, "invalid");
      }

      row.received = offset + chunk.size;

      if (fault === "bad_image") {
        row = null;
        return rejected(400, "invalid");
      }

      return fault === "lost_reply" ? UNKNOWN : status();
    },
  };

  return { api, log, received: () => row?.received ?? 0 };
}
