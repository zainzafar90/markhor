import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import { readBlockPage, type BlockPage } from "../../contract/run/block-contract.ts";
import { readEvent } from "../../contract/run/event-contract.ts";
import { createTranscriptStore } from "../store/transcript-store.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

function page(skip: BlockPage["queue_skip"]): ApiResult<BlockPage> {
  const { queue_skip: _dropped, ...rest } = readBlockPage(fixture("block-page-queue-skip.json"));

  return {
    kind: "ok",
    status: 200,
    value: skip === undefined ? rest : { ...rest, queue_skip: skip },
  };
}

test("a send queued after the page loaded gets its wait reason without a reload", async () => {
  const pages = [page(undefined), page("folder_busy")];
  const store = createTranscriptStore("c", {
    getBlocks: async () => pages.shift() ?? page(undefined),
    onUnauthorized: () => assert.fail("unexpected 401"),
    frames: null,
  });

  await store.load();
  assert.equal(store.queueSkip(), null);

  const accepted = readEvent(fixture("event-command-accepted.json"));

  store.applyEvent({ ...accepted, seq: store.appliedSeq() + 1 });
  await new Promise((done) => setTimeout(done, 0));

  assert.equal(store.queueSkip(), "folder_busy");
});
