import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlock, type Block } from "../../contract/run/block-contract.ts";
import { readEvent } from "../../contract/run/event-contract.ts";
import { foldEvent } from "./transcript-fold.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

function lookup(existing: Block[]): Parameters<typeof foldEvent>[1] {
  return {
    get: (blockId) => existing.find((block) => block.block_id === blockId),
    nextOrdinal: () => 9,
    from: () => [],
    rewoundBy: () => [],
  };
}

test("run.handoff folds into the divider block the server pages, below the last block", () => {
  const event = readEvent(fixture("event-run-handoff.json"));
  const served = readBlock(fixture("block-agent-switch.json"), "block");

  assert.deepEqual(foldEvent(event, lookup([])), [{ ...served, ordinal: 9 }]);
});

test("a divider folds once, however often its event is replayed", () => {
  const event = readEvent(fixture("event-run-handoff.json"));
  const served = readBlock(fixture("block-agent-switch.json"), "block");

  assert.deepEqual(foldEvent(event, lookup([served])), []);
});

test("the pick itself writes no block, since the divider waits for the first send", () => {
  const event = readEvent(fixture("event-conversation-agent-switched.json"));

  assert.deepEqual(foldEvent(event, lookup([])), []);
});
