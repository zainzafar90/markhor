import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import type { Tile } from "../../attachments/attachment-tile.ts";
import type { RewindReply } from "../../contract/transfer/rewind-reply-contract.ts";
import { memoryStorage } from "../../send/send-test-kit.ts";
import { createUnsentStore } from "../resend-unsent-store.ts";
import { keepingFilesRewind } from "./resend-keep-files.ts";

const REQUEST = { command_id: "01920000-0000-7000-8000-00000000000a", block_id: "b", expected: 1 };
const NEW = { id: "n1", state: { kind: "ready" } } as unknown as Tile;

function setup(reply: ApiResult<RewindReply>) {
  const staged = [NEW];
  const seen: { stagedMidRequest: number; restored: Tile[] } = {
    stagedMidRequest: -1,
    restored: [],
  };
  const newFiles = {
    gate: () => ({ kind: "ready" as const, ids: staged.map((tile) => tile.id) }),
    take: (ids: readonly string[]) => staged.splice(0).filter((tile) => ids.includes(tile.id)),
    restore: (tiles: readonly Tile[]) => void seen.restored.push(...tiles),
  };
  const api = {
    rewind: async () => {
      seen.stagedMidRequest = staged.length;

      return reply;
    },
  };

  return { newFiles, api, seen };
}

test("new uploads leave staging once the intent is saved, so a cancel cannot delete them", async () => {
  const { newFiles, api, seen } = setup({ kind: "unknown", reason: "lost" });
  const run = keepingFilesRewind({
    api,
    unsent: createUnsentStore(memoryStorage()),
    chat: "c-keep-1",
    copies: { current: [] },
    newFiles,
    imagesAsFiles: false,
  });

  await run(REQUEST, "edited");

  assert.equal(seen.stagedMidRequest, 0);
  assert.deepEqual(seen.restored, []);
});

test("a definitive refusal puts the new uploads back in staging", async () => {
  const { newFiles, api, seen } = setup({
    kind: "rejected",
    status: 409,
    error: { environment_id: null, error: "rewind_stale", message: "stale" },
    retryAfterMs: null,
  });
  const run = keepingFilesRewind({
    api,
    unsent: createUnsentStore(memoryStorage()),
    chat: "c-keep-2",
    copies: { current: [] },
    newFiles,
    imagesAsFiles: false,
  });

  await run(REQUEST, "edited");

  assert.deepEqual(seen.restored, [NEW]);
});
