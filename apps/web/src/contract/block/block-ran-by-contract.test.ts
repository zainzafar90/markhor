import assert from "node:assert/strict";
import { test } from "node:test";

import { readBlock } from "../run/block-contract.ts";

function userBlock(extra: Record<string, unknown>): unknown {
  return {
    block_id: "cmd:1",
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "user_text",
    text: "hi",
    status: "completed",
    recovery: null,
    ...extra,
  };
}

test("a page block carries the agent that ran its turn", () => {
  const block = readBlock(userBlock({ ran_by: { harness: "acp", acp_agent: "goose" } }), "block");

  assert.ok(block.kind === "user_text");
  assert.deepEqual(block.ran_by, { harness: "acp", acp_agent: "goose" });
});

test("a page block carries the model that ran its turn", () => {
  const block = readBlock(userBlock({ ran_by: { harness: "claude", model: "opus-4-5" } }), "block");

  assert.ok(block.kind === "user_text");
  assert.deepEqual(block.ran_by, { harness: "claude", model: "opus-4-5" });
});

test("a block without ran_by reads as before", () => {
  const block = readBlock(userBlock({}), "block");

  assert.ok(block.kind === "user_text");
  assert.equal(block.ran_by, undefined);
});

test("an unknown harness in ran_by is refused", () => {
  assert.throws(() => readBlock(userBlock({ ran_by: { harness: "nope" } }), "block"));
});
