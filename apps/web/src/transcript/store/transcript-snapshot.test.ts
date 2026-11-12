import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import { readBlockPage, type BlockPage } from "../../contract/run/block-contract.ts";
import { readEvent } from "../../contract/run/event-contract.ts";
import { createTranscriptStore } from "./transcript-store.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function load(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

const page = readBlockPage(load("block-page.json"));
const text = readEvent(load("event-run-text.json"));
const cached: BlockPage = { ...page, seq: 3, blocks: page.blocks.slice(0, 2) };

function setup(snapshot: BlockPage | null) {
  const server = Promise.withResolvers<ApiResult<BlockPage>>();
  const saved: BlockPage[] = [];
  const store = createTranscriptStore(text.conversation_id ?? "", {
    getBlocks: () => server.promise,
    onUnauthorized: () => assert.fail("unexpected 401"),
    snapshots: {
      read: async () => snapshot,
      save: async (_id, value) => {
        saved.push(value);
      },
    },
  });

  return { server, saved, store, loading: store.load() };
}

const tick = (): Promise<void> => new Promise((resolve) => setImmediate(resolve));

test("the snapshot shows at once as syncing, then the server page replaces it", async () => {
  const { server, saved, store, loading } = setup(cached);

  await tick();
  assert.equal(store.phase().kind, "syncing");
  assert.deepEqual(
    store.blocks.order().toSorted(),
    cached.blocks.map((block) => block.block_id).toSorted(),
  );

  store.applyEvent({ ...text, seq: page.seq + 1 });
  server.resolve({ kind: "ok", status: 200, value: page });
  await loading;

  assert.equal(store.phase().kind, "ready");
  assert.equal(store.appliedSeq(), page.seq + 1);
  assert.equal(store.blocks.order().length, page.blocks.length);
  assert.deepEqual(saved, [page]);
});

test("a failed server load keeps the snapshot visible with the error", async () => {
  const { server, store, loading } = setup(cached);

  await tick();
  server.resolve({ kind: "unknown", reason: "offline" });
  await loading;

  assert.deepEqual(store.phase(), {
    kind: "error",
    message: "No reply from this server. It may have gone through; check before trying again.",
  });
  assert.equal(store.blocks.order().length, cached.blocks.length);
});

test("an offline failure faster than the snapshot read still shows the snapshot", async () => {
  const snapshot = Promise.withResolvers<BlockPage | null>();
  const store = createTranscriptStore(text.conversation_id ?? "", {
    getBlocks: async () => ({ kind: "unknown", reason: "offline" }),
    onUnauthorized: () => assert.fail("unexpected 401"),
    snapshots: {
      read: () => snapshot.promise,
      save: async () => {},
    },
  });
  const loading = store.load();

  await tick();
  snapshot.resolve(cached);
  await loading;

  assert.equal(store.phase().kind, "error");
  assert.equal(store.blocks.order().length, cached.blocks.length);
  assert.equal(store.environmentId(), cached.environment_id);
});

test("a snapshot that arrives after the server page is ignored", async () => {
  const server = Promise.withResolvers<ApiResult<BlockPage>>();
  const snapshot = Promise.withResolvers<BlockPage | null>();
  const store = createTranscriptStore(text.conversation_id ?? "", {
    getBlocks: () => server.promise,
    onUnauthorized: () => assert.fail("unexpected 401"),
    snapshots: {
      read: () => snapshot.promise,
      save: async () => {},
    },
  });
  const loading = store.load();

  server.resolve({ kind: "ok", status: 200, value: page });
  await loading;
  snapshot.resolve(cached);
  await tick();

  assert.equal(store.phase().kind, "ready");
  assert.equal(store.blocks.order().length, page.blocks.length);
});

test("without a snapshot the transcript loads as before", async () => {
  const { server, store, loading } = setup(null);

  await tick();
  assert.equal(store.phase().kind, "loading");
  server.resolve({ kind: "ok", status: 200, value: page });
  await loading;
  assert.equal(store.phase().kind, "ready");
});

test("a reload while syncing keeps the snapshot marked syncing", async () => {
  const { server, store, loading } = setup(cached);

  await tick();

  const again = store.load();

  assert.equal(store.phase().kind, "syncing");
  server.resolve({ kind: "ok", status: 200, value: page });
  await Promise.all([loading, again]);
  assert.equal(store.phase().kind, "ready");
});
