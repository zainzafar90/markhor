import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { readEvent } from "../../contract/run/event-contract.ts";
import { foldEvent } from "./transcript-fold.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function event(name: string) {
  return readEvent(JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8")));
}

function lookup(blocks: Block[]) {
  return {
    get: (blockId: string) => blocks.find((block) => block.block_id === blockId),
    nextOrdinal: () => blocks.length + 1,
    from: () => [],
    rewoundBy: () => [],
  };
}

test("an imported user message becomes a sent user block, once", () => {
  const imported = event("event-conversation-message-imported.json");
  const [block] = foldEvent(imported, lookup([]));

  assert.deepEqual(block, {
    block_id: `imp:${imported.conversation_id}:0`,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "user_text",
    text: "Fix the flaky login test",
    status: "completed",
    recovery: null,
  });
  assert.deepEqual(foldEvent(imported, lookup(block ? [block] : [])), []);
});

test("an imported reply is assistant text, and import and todo events add no block", () => {
  const imported = event("event-conversation-message-imported.json");
  const reply = { ...imported, data: { block_id: "imp:x:1", role: "assistant", text: "Done." } };
  const parsed = readEvent(reply);

  assert.equal(foldEvent(parsed, lookup([]))[0]?.kind, "assistant_text");
  assert.deepEqual(foldEvent(event("event-conversation-imported.json"), lookup([])), []);
  assert.deepEqual(foldEvent(event("event-run-todos.json"), lookup([])), []);
});
