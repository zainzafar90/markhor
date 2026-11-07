import assert from "node:assert/strict";
import test from "node:test";

import { readBlock } from "./block-contract.ts";
import { readToolEvent } from "./tool-event-contract.ts";
import { DEFAULT_TOOL_FACTS, toolFactsOf } from "./tool-facts-contract.ts";

const OLD_BLOCK = {
  block_id: "tool:r:t1",
  ordinal: 3,
  command_id: null,
  run_id: null,
  kind: "tool",
  tool_id: "t1",
  name: "Bash",
  input_preview: "{}",
  input_blob_id: null,
  is_error: null,
  output_preview: null,
  blob_id: null,
};

const FACTS = { kind: "edit", target: "src/a.ts", added: 5, removed: 3 };

test("a tool block without facts reads as the default", () => {
  const block = readBlock(OLD_BLOCK, "b");

  assert.equal(block.kind === "tool" ? toolFactsOf(block) : null, DEFAULT_TOOL_FACTS);
});

test("a tool block carries its facts", () => {
  const block = readBlock({ ...OLD_BLOCK, facts: FACTS }, "b");

  assert.deepEqual(block.kind === "tool" ? toolFactsOf(block) : null, FACTS);
});

test("an unknown tool kind is refused", () => {
  assert.throws(() => readBlock({ ...OLD_BLOCK, facts: { ...FACTS, kind: "magic" } }, "b"));
});

test("a tool call event reads facts, and old events read none", () => {
  const data = { tool_id: "t1", name: "Edit", input_preview: "{}", input_blob_id: null };
  const old = readToolEvent("run.tool_call", data, "e");
  const fresh = readToolEvent("run.tool_call", { ...data, facts: FACTS }, "e");

  assert.equal(old.type === "run.tool_call" ? old.data.facts : "wrong", undefined);
  assert.deepEqual(fresh.type === "run.tool_call" ? fresh.data.facts : null, FACTS);
});
