import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlockPage } from "../../contract/run/block-contract.ts";
import { createTranscriptStore } from "../store/transcript-store.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);
const page = readBlockPage(
  JSON.parse(readFileSync(new URL("block-page-active-run.json", FIXTURES), "utf8")),
);

function storeFor(value: typeof page) {
  return createTranscriptStore("c", {
    getBlocks: async () => ({ kind: "ok", status: 200, value }),
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
}

test("a reloaded chat gets the running run's elapsed from the page", async () => {
  const store = storeFor(page);

  await store.load();

  const run = page.active_run;

  assert.ok(run);
  assert.equal(store.runClock.timing(run.run_id)?.startedAt, Date.parse(run.started_at));
});

test("the activity line is derived from the reloaded blocks", async () => {
  const store = storeFor(page);

  await store.load();

  assert.equal(store.activeRunId(), page.active_run?.run_id);
  assert.equal(store.blocks.activity(store.activeRunId()).label, "Running `pnpm test`");
});

test("the activity line shows when the prompt is outside the loaded page", async () => {
  const withoutPrompt = { ...page, blocks: page.blocks.filter((b) => b.kind !== "user_text") };
  const store = storeFor(withoutPrompt);

  await store.load();

  assert.equal(store.activeRunId(), page.active_run?.run_id);
});

test("a page without an active run seeds no time", async () => {
  const { active_run: _dropped, ...idle } = page;
  const store = storeFor(idle);

  await store.load();

  assert.equal(store.runClock.timing("01920000-0000-7000-8000-00000000b002"), null);
});
