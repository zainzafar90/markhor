import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/zenro-api.ts";
import type { OkReply } from "../contract/reply-contract.ts";
import {
  CONVERSATION,
  ENVIRONMENT,
  manualClock,
  memoryStorage,
  settle,
} from "../send/send-test-kit.ts";
import type { AttachmentApi } from "./attachment-api.ts";
import { createAttachmentStaging } from "./attachment-staging.ts";
import { fakeUploads } from "./attachment-upload-kit.ts";

function setup(storage = memoryStorage()) {
  const server = fakeUploads();
  const removed: string[] = [];
  const api: AttachmentApi = {
    ...server.api,
    async removeAttachment(id): Promise<ApiResult<OkReply>> {
      removed.push(id);
      return { kind: "ok", status: 200, value: { environment_id: ENVIRONMENT } };
    },
    async attachmentBytes() {
      return { kind: "unknown", reason: "not in this test" };
    },
  };
  const staging = createAttachmentStaging({
    api,
    clock: manualClock(),
    storage,
    scope: "vps",
    now: () => 1,
  });

  return { staging, removed, storage, server };
}

async function flush(): Promise<void> {
  for (let step = 0; step < 10; step += 1) {
    await settle();
  }
}

const text = (name: string, size = 5): File =>
  new File([new Uint8Array(size)], name, { type: "text/plain" });

test("a staged file uploads, turns ready and is kept in the draft", async () => {
  const { staging, storage } = setup();

  staging.add(CONVERSATION, [text("notes.txt")]);
  assert.equal(staging.tiles(CONVERSATION)[0]?.state.kind, "preparing");
  await flush();

  assert.equal(staging.tiles(CONVERSATION)[0]?.state.kind, "ready");
  assert.equal(storage.items.size, 1);
});

test("an over-limit file is refused on its own tile and the others still go", async () => {
  const { staging } = setup();

  staging.add(CONVERSATION, [text("big.bin", 26 * 1024 * 1024), text("ok.txt")]);
  await flush();

  assert.deepEqual(
    staging.tiles(CONVERSATION).map((tile) => tile.state.kind),
    ["refused", "ready"],
  );
});

test("removing a tile deletes its upload and its draft entry", async () => {
  const { staging, removed, storage } = setup();

  staging.add(CONVERSATION, [text("notes.txt")]);
  await flush();

  const [tile] = staging.tiles(CONVERSATION);

  assert.ok(tile);
  staging.remove(CONVERSATION, tile.id);
  assert.deepEqual(removed, [tile.id]);
  assert.equal(staging.tiles(CONVERSATION).length, 0);
  assert.equal(storage.items.size, 0);
});

test("a reload keeps finished uploads as tiles and marks lost ones", async () => {
  const first = setup();

  first.staging.add(CONVERSATION, [text("notes.txt")]);
  await flush();

  const again = setup(first.storage);
  const restored = again.staging.tiles(CONVERSATION);

  assert.equal(restored[0]?.state.kind, "ready");
  await flush();
  assert.equal(again.staging.tiles(CONVERSATION)[0]?.state.kind, "lost");
});

test("the outbox waits for a taken upload and learns when it is ready", async () => {
  const { staging } = setup();

  staging.add(CONVERSATION, [text("notes.txt")]);

  const ids = staging.take(CONVERSATION).map((tile) => tile.id);
  const waited = staging.wait(ids);

  assert.equal(staging.tiles(CONVERSATION).length, 0);
  await flush();
  assert.deepEqual(await waited, { kind: "ready" });
});
