import assert from "node:assert/strict";
import test from "node:test";

import { readBlock } from "./block-contract.ts";
import { readToolEvent } from "./tool-event-contract.ts";
import { DEFAULT_TOOL_FACTS, editPathsOf, toolFactsOf } from "./tool-facts-contract.ts";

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

test("facts carry every changed path, and one file falls back to the target", () => {
  const many = readBlock({ ...OLD_BLOCK, facts: { ...FACTS, paths: ["a.ts", "b.ts"] } }, "b");
  const facts = many.kind === "tool" ? toolFactsOf(many) : DEFAULT_TOOL_FACTS;

  assert.deepEqual(editPathsOf(facts), ["a.ts", "b.ts"]);
  assert.deepEqual(editPathsOf({ ...DEFAULT_TOOL_FACTS, target: "src/a.ts" }), ["src/a.ts"]);
  assert.deepEqual(editPathsOf(DEFAULT_TOOL_FACTS), []);
  assert.throws(() => readBlock({ ...OLD_BLOCK, facts: { ...FACTS, paths: [1] } }, "b"));
});

test("facts carry a sub-agent's progress, and a bad status is refused", () => {
  const subagent = { status: "running", tool_uses: 2, total_tokens: 90, steps: ["Read", "Grep"] };
  const block = readBlock({ ...OLD_BLOCK, facts: { ...FACTS, kind: "agent", subagent } }, "b");
  const facts = block.kind === "tool" ? toolFactsOf(block) : DEFAULT_TOOL_FACTS;

  assert.deepEqual(facts.subagent, subagent);
  assert.throws(() =>
    readBlock(
      { ...OLD_BLOCK, facts: { ...FACTS, subagent: { ...subagent, status: "lost" } } },
      "b",
    ),
  );
});

const CMD = { kind: "command", target: "pnpm dev", added: null, removed: null };

test("step facts read when present and stay absent otherwise", () => {
  const full = { ...CMD, description: "Start it", background: true, stops: "bg1" };
  const block = readBlock({ ...OLD_BLOCK, facts: full }, "b");

  assert.deepEqual(block.kind === "tool" ? toolFactsOf(block) : null, full);

  const plain = readBlock({ ...OLD_BLOCK, facts: { ...CMD, background: false } }, "b");

  assert.deepEqual(plain.kind === "tool" ? toolFactsOf(plain) : null, CMD);
});

test("step facts of the wrong type are refused", () => {
  assert.throws(() => readBlock({ ...OLD_BLOCK, facts: { ...CMD, background: "yes" } }, "b"));
  assert.throws(() => readBlock({ ...OLD_BLOCK, facts: { ...CMD, description: 4 } }, "b"));
});

const KEPT_IMAGE = {
  attachment_id: "01920000-0000-7000-8000-0000000a7101",
  name: "tool-image-1.png",
  mime: "image/png",
  kind: "image",
  size: 10,
  width: null,
  height: null,
  thumbnail: false,
};

test("a tool block without images reads as having none", () => {
  const block = readBlock(OLD_BLOCK, "b");

  assert.equal(block.kind === "tool" ? block.images : null, undefined);
});

test("a tool block carries its kept images", () => {
  const block = readBlock({ ...OLD_BLOCK, images: [KEPT_IMAGE] }, "b");

  assert.equal(block.kind === "tool" ? block.images?.[0]?.name : null, "tool-image-1.png");
});

test("a tool result event carries its kept images or none", () => {
  const data = { tool_id: "t1", is_error: false, output_preview: "", blob_id: null };
  const plain = readToolEvent("run.tool_result", data, "e");
  const kept = readToolEvent("run.tool_result", { ...data, images: [KEPT_IMAGE] }, "e");

  assert.equal(plain.type === "run.tool_result" ? plain.data.images : null, undefined);
  assert.equal(kept.type === "run.tool_result" ? kept.data.images?.length : null, 1);
});
