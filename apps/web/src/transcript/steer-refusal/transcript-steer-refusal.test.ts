import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlock, readBlockPage } from "../../contract/run/block-contract.ts";
import { readEvent } from "../../contract/run/event-contract.ts";
import { createTranscriptStore } from "../store/transcript-store.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function load(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

const refused = readEvent(load("steer-event-refused.json"));
const plain = readEvent(load("event-command-requeued.json"));
const steering = readBlock(load("block-user-steering.json"), "block");
const page = readBlockPage(load("block-page.json"));

async function readyStore() {
  const store = createTranscriptStore(refused.conversation_id ?? "", {
    getBlocks: async () => ({
      kind: "ok",
      status: 200,
      value: { ...page, seq: 12, blocks: [steering] },
    }),
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await store.load();

  return store;
}

test("a requeue with a reason reads it; an older requeue reads none", () => {
  assert.ok(refused.type === "command.requeued" && refused.data.reason?.includes("waiting"));
  assert.ok(plain.type === "command.requeued" && plain.data.reason === undefined);
});

test("a refused steer is told to the composer and its text stays queued", async () => {
  const store = await readyStore();

  store.applyEvent({ ...refused, seq: 13 });

  const kept = store.blocks.get(steering.block_id);

  assert.ok(kept?.kind === "user_text");
  assert.equal(kept.status, "queued");
  assert.equal(kept.text, "Use the staging config instead.");
  assert.equal(store.steerRefusals.latest()?.commandId, steering.command_id);
  assert.match(store.steerRefusals.latest()?.reason ?? "", /waiting/);
});

test("a plain requeue says nothing, and clearing forgets the refusal", async () => {
  const store = await readyStore();
  let heard = 0;

  store.steerRefusals.subscribe(() => {
    heard += 1;
  });
  store.applyEvent({ ...plain, seq: 13 });
  assert.equal(store.steerRefusals.latest(), null);

  store.applyEvent({ ...refused, seq: 14 });
  store.steerRefusals.clear();
  assert.equal(store.steerRefusals.latest(), null);
  assert.equal(heard, 2);
});
