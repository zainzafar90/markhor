import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlock, readBlockPage, type BlockPage } from "../../contract/run/block-contract.ts";
import { readEvent, type MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createTranscriptStore, type TranscriptStore } from "../store/transcript-store.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

const events = readdirSync(FIXTURES)
  .filter((name) => name.startsWith("event-"))
  .map((name) => readEvent(fixture(name)));
const page = readBlockPage(fixture("block-page.json"));
const questionBlock = readBlock(fixture("block-question.json"), "block");

function byType(type: MarkhorEvent["type"]): MarkhorEvent {
  return events.find((event) => event.type === type) ?? assert.fail(`no ${type} fixture`);
}

async function readyStore(): Promise<TranscriptStore> {
  const empty: BlockPage = { ...page, seq: 0, blocks: [], next_before: null };
  const store = createTranscriptStore("c", {
    getBlocks: async () => ({ kind: "ok", status: 200, value: empty }),
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await store.load();
  return store;
}

test("a question adds a pending block that its answer resolves", async () => {
  const store = await readyStore();

  store.applyEvent(byType("command.accepted"));
  store.applyEvent(byType("run.started"));

  const ordinal = store.blocks.nextOrdinal();
  store.applyEvent(byType("run.question_asked"));

  assert.deepEqual(store.blocks.get(questionBlock.block_id), { ...questionBlock, ordinal });
  assert.equal(store.blocks.newestAwaiting(), questionBlock.block_id);

  store.applyEvent(byType("run.question_answered"));

  const resolved = store.blocks.get(questionBlock.block_id);
  assert.ok(resolved?.kind === "question");
  assert.equal(resolved.status, "answered");
  assert.deepEqual(resolved.answers, [{ question_id: "q1", labels: ["Node test"], other: null }]);
  assert.equal(store.blocks.newestAwaiting(), null);
});
