import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import type { Tile } from "../../attachments/attachment-tile.ts";
import type { RewindReply } from "../../contract/transfer/rewind-reply-contract.ts";
import { memoryStorage } from "../../send/send-test-kit.ts";
import { createUnsentStore } from "../resend-unsent-store.ts";
import { keepingFilesRewind } from "./resend-keep-files.ts";

const REQUEST = {
  command_id: "01920000-0000-7000-8000-00000000000a",
  block_id: "b",
  expected: 1,
};
const NEW = {
  id: "01920000-0000-7000-8000-0000000000a1",
  state: { kind: "ready" },
} as unknown as Tile;

const REFUSED: ApiResult<RewindReply> = {
  kind: "rejected",
  status: 409,
  error: { environment_id: null, error: "rewind_stale", message: "stale" },
  retryAfterMs: null,
};

function setup(reply: ApiResult<RewindReply>, saved: "saved" | "failed" = "saved") {
  const staged = [NEW];
  const seen: { stagedMidRequest: number; restored: Tile[]; staged: Tile[] } = {
    stagedMidRequest: -1,
    restored: [],
    staged,
  };
  const newFiles = {
    gate: () => ({
      kind: "ready" as const,
      ids: staged.map((tile) => tile.id),
    }),
    take: (ids: readonly string[]) => staged.splice(0).filter((tile) => ids.includes(tile.id)),
    restore: (tiles: readonly Tile[]) => {
      seen.restored.push(...tiles);
      /* adopt tracks tiles even when the save fails */
      staged.push(...tiles);

      return saved === "saved"
        ? { kind: "saved" as const }
        : { kind: "failed" as const, error: "full" };
    },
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
    cancelled: () => false,
    discard: async () => {},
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
    cancelled: () => false,
    discard: async () => {},
    imagesAsFiles: false,
  });

  await run(REQUEST, "edited");

  assert.deepEqual(seen.restored, [NEW]);
});

function rigged(saved: "saved" | "failed", cancelled: boolean) {
  const { newFiles, api, seen } = setup(REFUSED, saved);
  const unsent = createUnsentStore(memoryStorage());
  const discarded: string[] = [];
  const run = keepingFilesRewind({
    api,
    unsent,
    chat: "c-keep-3",
    copies: { current: [] },
    newFiles,
    cancelled: () => cancelled,
    discard: async (ids) => void discarded.push(...ids),
    imagesAsFiles: false,
  });

  return { run, unsent, seen, discarded };
}

test("a refusal whose restore storage rejected keeps the intent", async () => {
  const { run, unsent } = rigged("failed", false);

  await run(REQUEST, "edited");

  assert.equal(unsent.list("c-keep-3").length, 1);
});

test("a refusal whose restore was saved drops the intent", async () => {
  const { run, unsent } = rigged("saved", false);

  await run(REQUEST, "edited");

  assert.equal(unsent.list("c-keep-3").length, 0);
});

test("a refusal after cancel discards the new uploads instead of restoring", async () => {
  const { run, unsent, seen, discarded } = rigged("saved", true);

  await run(REQUEST, "edited");

  assert.deepEqual(seen.restored, []);
  assert.deepEqual(discarded, [NEW.id]);
  assert.equal(unsent.list("c-keep-3").length, 0);
});

test("a failed restore save leaves the files with the intent, not the editor", async () => {
  const { newFiles, api, seen } = setup(REFUSED, "failed");
  const copies = { current: ["copy-1"] };
  const run = keepingFilesRewind({
    api,
    unsent: createUnsentStore(memoryStorage()),
    chat: "c-keep-4",
    copies,
    newFiles,
    cancelled: () => false,
    discard: async () => {},
    imagesAsFiles: false,
  });

  await run(REQUEST, "edited");

  assert.deepEqual(seen.staged, []);
  assert.deepEqual(copies.current, []);
});
