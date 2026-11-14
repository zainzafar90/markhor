import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import type { OkReply } from "../contract/conversation/reply-contract.ts";
import {
  CONVERSATION,
  ENVIRONMENT,
  manualClock,
  memoryStorage,
  settle,
} from "../send/send-test-kit.ts";
import type { AttachmentApi } from "./attachment-api.ts";
import type { StagingOptions } from "./attachment-staging-life.ts";
import { createAttachmentStaging } from "./attachment-staging.ts";
import { fakeUploads, fakeUrls, heldPrepare, type Fault } from "./attachment-upload-kit.ts";

function setup(
  storage = memoryStorage(),
  extra: Partial<StagingOptions> = {},
  faults: Fault[] = [],
) {
  const server = fakeUploads(faults);
  const clock = manualClock();
  const removed: string[] = [];
  const api: AttachmentApi = {
    ...server.api,
    async removeAttachment(id): Promise<ApiResult<OkReply>> {
      removed.push(id);
      return { kind: "ok", status: 200, value: { environment_id: ENVIRONMENT } };
    },
    async copyAttachment() {
      return { kind: "unknown", reason: "not in this test" };
    },
    async attachmentBytes() {
      return { kind: "unknown", reason: "not in this test" };
    },
  };
  const staging = createAttachmentStaging({
    api,
    clock,
    storage,
    scope: "vps",
    now: () => 1,
    ...extra,
  });

  return { staging, removed, storage, server, clock };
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

  const ids = staging
    .take(
      CONVERSATION,
      staging.tiles(CONVERSATION).map((tile) => tile.id),
    )
    .map((tile) => tile.id);
  const waited = staging.wait(ids);

  assert.equal(staging.tiles(CONVERSATION).length, 0);
  await flush();
  assert.deepEqual(await waited, { kind: "ready" });
});

test("taking named tiles leaves a tile added after them", async () => {
  const { staging } = setup();

  staging.add(CONVERSATION, [text("sent.txt")]);

  const sent = staging.tiles(CONVERSATION).map((tile) => tile.id);

  staging.add(CONVERSATION, [text("later.txt")]);
  staging.take(CONVERSATION, sent);

  assert.deepEqual(
    staging.tiles(CONVERSATION).map((tile) => tile.name),
    ["later.txt"],
  );
});

test("a tile removed while it prepares never leaves a preview URL behind", async () => {
  const urls = fakeUrls();
  const held = heldPrepare();
  const { staging } = setup(memoryStorage(), { urls, prepare: held.prepare });

  staging.add(CONVERSATION, [text("notes.txt")]);
  await flush();
  staging.remove(CONVERSATION, staging.tiles(CONVERSATION)[0]?.id ?? "");
  held.release();
  await flush();

  assert.equal(urls.live.size, 0);
});

test("a shown preview is revoked on removal", async () => {
  const urls = fakeUrls();
  const held = heldPrepare();
  const { staging } = setup(memoryStorage(), { urls, prepare: held.prepare });

  staging.add(CONVERSATION, [text("notes.txt")]);
  held.release();
  await flush();
  assert.equal(urls.live.size, 1);
  staging.remove(CONVERSATION, staging.tiles(CONVERSATION)[0]?.id ?? "");

  assert.equal(urls.live.size, 0);
});

test("dispose revokes previews and stops uploads and their retry timers", async () => {
  const urls = fakeUrls();
  const held = heldPrepare();
  const { staging, server, clock } = setup(memoryStorage(), { urls, prepare: held.prepare }, [
    "unknown",
    "unknown",
  ]);

  staging.add(CONVERSATION, [text("notes.txt")]);
  held.release();
  await flush();
  assert.equal(staging.tiles(CONVERSATION)[0]?.state.kind, "waiting");

  const calls = server.log.length;

  staging.dispose();
  await clock.advance(60_000);
  await flush();

  assert.equal(server.log.length, calls);
  assert.equal(urls.live.size, 0);
});

test("adopted files show as ready tiles and are kept in the draft", () => {
  const { staging, storage } = setup();
  const ref = {
    attachment_id: "01920000-0000-7000-8000-0000000000f1",
    name: "kept.png",
    mime: "image/png",
    kind: "image" as const,
    size: 4,
    width: null,
    height: null,
    thumbnail: false,
  };

  staging.adopt(CONVERSATION, [ref]);

  assert.equal(staging.tiles(CONVERSATION)[0]?.name, "kept.png");
  assert.equal(staging.tiles(CONVERSATION)[0]?.state.kind, "ready");
  assert.equal(storage.items.size, 1);
});

const keptRef = {
  attachment_id: "01920000-0000-7000-8000-0000000000f2",
  name: "twice.png",
  mime: "image/png",
  kind: "image" as const,
  size: 4,
  width: null,
  height: null,
  thumbnail: false,
};

test("adopting the same file twice shows one tile", () => {
  const { staging } = setup();

  staging.adopt(CONVERSATION, [keptRef]);
  staging.adopt(CONVERSATION, [keptRef]);

  assert.equal(staging.tiles(CONVERSATION).length, 1);
});

test("adopt reports a draft that storage refused", () => {
  const storage = memoryStorage();
  const { staging } = setup({
    ...storage,
    setItem: () => {
      throw new Error("quota");
    },
  });

  assert.equal(staging.adopt(CONVERSATION, [keptRef]).kind, "failed");
});

test("a revived session stages files again after a dispose", async () => {
  const { staging } = setup();

  staging.dispose();
  staging.revive();
  staging.add(CONVERSATION, [text("again.txt")]);
  await flush();

  assert.equal(staging.tiles(CONVERSATION)[0]?.state.kind, "ready");
});
