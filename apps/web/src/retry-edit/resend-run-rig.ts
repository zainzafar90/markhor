import assert from "node:assert/strict";

import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import type { RewindPreview, RewindRequest } from "../contract/transfer/rewind-contract.ts";
import type { RewindReply } from "../contract/transfer/rewind-reply-contract.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import { finishResend } from "./resend-finish.ts";
import { resendRewind } from "./resend-rewind.ts";
import type { ResendDeps } from "./resend-run.ts";
import { createUnsentStore, type Unsent } from "./resend-unsent-store.ts";

export const ENV = "00000000-0000-7000-8000-000000000001";

export function preview(patch: Partial<RewindPreview> = {}): RewindPreview {
  return {
    environment_id: ENV,
    run_id: "r",
    ordinal: 3,
    turns: 1,
    chat: { state: "available" },
    files: { state: "available", files: [], skipped: [] },
    ...patch,
  };
}

export function ok<T>(value: T): ApiResult<T> {
  return { kind: "ok", status: 200, value };
}

export function reply(text: string): RewindReply {
  return {
    environment_id: ENV,
    replayed: false,
    state: { rewind_id: uuidV7(), from_ordinal: 3, turns: 1, files_restored: 0, undoable: true },
    text,
  };
}

export type Rig = {
  deps: ResendDeps;
  calls: string[];
  sent: string[];
  unsent: ReturnType<typeof createUnsentStore>;
};

export function rig(options: {
  preview?: ApiResult<RewindPreview>;
  rewind?: ApiResult<RewindReply>;
  sendFails?: boolean;
  seen?: number[];
  ids?: string[];
  during?: Array<readonly Unsent[]>;
  cancelled?: () => boolean;
}): Rig {
  const calls: string[] = [];
  const sent: string[] = [];
  const unsent = createUnsentStore(memoryStorage());
  const api = {
    previewRewind: async () => {
      calls.push("preview");
      return options.preview ?? ok(preview());
    },
    rewind: async (_chat: string, body: RewindRequest) => {
      options.seen?.push(body.expected);
      options.ids?.push(body.command_id);
      options.during?.push(unsent.list("c1"));
      calls.push(`rewind:${body.files === undefined ? "chat" : "files"}`);
      return options.rewind ?? ok(reply("server text"));
    },
  };
  const deps: ResendDeps = {
    api,
    rewind: resendRewind({ api, unsent }, "c1"),
    chat: "c1",
    newestUserOrdinal: () => 7,
    onUnauthorized: () => assert.fail("unexpected 401"),
    cancelled: options.cancelled ?? (() => false),
    finish: (text, id) =>
      finishResend(
        {
          unsent,
          send: () => {
            sent.push(text);

            return options.sendFails === true
              ? { kind: "failed", message: "Not sent: still connecting." }
              : { kind: "sent" };
          },
        },
        "c1",
        id,
        text,
      ),
  };

  return { deps, calls, sent, unsent };
}
