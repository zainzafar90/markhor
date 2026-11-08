import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlockPage } from "../contract/run/block-contract.ts";
import { createTranscriptStore } from "../transcript/store/transcript-store.ts";
import { QUEUE_SKIP_TEXT, queueSkipText } from "./queue-skip-text.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);
const skipped = readBlockPage(
  JSON.parse(readFileSync(new URL("block-page-queue-skip.json", FIXTURES), "utf8")),
);

function storeFor(value: typeof skipped) {
  return createTranscriptStore("c", {
    getBlocks: async () => ({ kind: "ok", status: 200, value }),
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
}

test("every contract skip reason has its own text", () => {
  assert.deepEqual(Object.keys(QUEUE_SKIP_TEXT).toSorted(), ["folder_busy", "restore_blocked"]);

  for (const text of Object.values(QUEUE_SKIP_TEXT)) {
    assert.ok(text.length > 0);
  }
});

test("no reason means no text", () => {
  assert.equal(queueSkipText(null), null);
  assert.equal(queueSkipText("folder_busy"), QUEUE_SKIP_TEXT.folder_busy);
});

test("the reason on the newest page reaches the store, and its absence clears it", async () => {
  const store = storeFor(skipped);

  await store.load();
  assert.equal(store.queueSkip(), "restore_blocked");

  const { queue_skip: _dropped, ...running } = skipped;
  const next = storeFor(running);

  await next.load();
  assert.equal(next.queueSkip(), null);
});
