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

test("run.compacted folds into the same divider block the server pages", () => {
  const event = readEvent(fixture("event-run-compacted.json"));
  const served = readBlock(fixture("block-compaction.json"), "block");

  assert.deepEqual(foldEvent(event, lookup([])), [served]);
});

test("a compaction folds once, however often it is replayed", () => {
  const event = readEvent(fixture("event-run-compacted.json"));
  const served = readBlock(fixture("block-compaction.json"), "block");

  assert.deepEqual(foldEvent(event, lookup([served])), []);
});

test("a context reading changes no block", () => {
  assert.deepEqual(foldEvent(readEvent(fixture("event-run-context.json")), lookup([])), []);
});
