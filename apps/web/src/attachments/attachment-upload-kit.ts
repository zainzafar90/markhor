import type { ApiResult } from "../api/markhor-api.ts";
import type { AttachmentStatus, NewAttachment } from "../contract/workspace/attachment-contract.ts";
import { ENVIRONMENT, rejected, UNKNOWN } from "../send/send-test-kit.ts";
import type { AttachmentApi } from "./attachment-api.ts";
import type { PrepareResult } from "./attachment-prepare.ts";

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

export function fakeUrls() {
  const live = new Set<string>();
  let next = 0;

  return {
    live,
    createObjectURL: (): string => {
      next += 1;
      live.add(`blob:${next}`);
      return `blob:${next}`;
    },
    revokeObjectURL: (url: string): void => {
      live.delete(url);
    },
  };
}

/* a preview-bearing file, held until released */
export function heldPrepare() {
  const gate = Promise.withResolvers<void>();
  const prepare = async (file: File, id: string): Promise<PrepareResult> => {
    await gate.promise;

    const body = { attachment_id: id, name: file.name, mime: file.type, size: file.size };

    return { ok: true, prepared: { body: { ...body, kind: "file" }, blob: file, preview: file } };
  };

  return { prepare, release: () => gate.resolve() };
}
