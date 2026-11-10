import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { sameIds, toolDisplaySetting, visibleOrder } from "./feel-tool-display.ts";

function tool(id: string, isError: boolean | null, name = "Bash"): Block {
  return {
    block_id: id,
    ordinal: 1,
    command_id: null,
    run_id: "r",
    kind: "tool",
    tool_id: id,
    name,
    input_preview: "{}",
    input_blob_id: null,
    is_error: isError,
    output_preview: "",
    blob_id: null,
  };
}

const text: Block = {
  block_id: "t",
  ordinal: 1,
  command_id: null,
  run_id: "r",
  kind: "assistant_text",
  text: "hi",
};

const BLOCKS = new Map<string, Block>([
  ["ok", tool("ok", false)],
  ["bad", tool("bad", true)],
  ["live", tool("live", null)],
  ["plan", tool("plan", false, "ExitPlanMode")],
  ["t", text],
]);
const ORDER = ["ok", "bad", "live", "plan", "t"];

test("hide successful keeps the block Find shows", () => {
  assert.deepEqual(visibleOrder(ORDER, BLOCKS, "hide-successful", "ok"), [
    "ok",
    "bad",
    "live",
    "plan",
    "t",
  ]);
});

test("show all returns the same array", () => {
  assert.equal(visibleOrder(ORDER, BLOCKS, "all"), ORDER);
});

test("hide successful drops finished calls only", () => {
  assert.deepEqual(visibleOrder(ORDER, BLOCKS, "hide-successful"), ["bad", "live", "plan", "t"]);
});

test("hide all drops every call but failures and plans", () => {
  assert.deepEqual(visibleOrder(ORDER, BLOCKS, "hide-all"), ["bad", "plan", "t"]);
});

test("unknown ids stay in place", () => {
  assert.deepEqual(visibleOrder(["gone"], BLOCKS, "hide-all"), ["gone"]);
});

test("same ids compares by position", () => {
  assert.ok(sameIds(["a", "b"], ["a", "b"]));
  assert.ok(!sameIds(["a", "b"], ["b", "a"]));
});

test("tool display reads known values only", () => {
  assert.equal(toolDisplaySetting.parse("hide-all"), "hide-all");
  assert.equal(toolDisplaySetting.parse("loud"), "all");
});

function reply(id: string, run: string, kind: "assistant_text" | "reasoning"): Block {
  return { ...text, block_id: id, run_id: run, kind, text: id } as Block;
}

test("zen keeps the last reply of each run, failures and plans", () => {
  const blocks = new Map<string, Block>([
    ["think", reply("think", "r1", "reasoning")],
    ["a1", reply("a1", "r1", "assistant_text")],
    ["ok", tool("ok", false)],
    ["a2", reply("a2", "r1", "assistant_text")],
    ["bad", tool("bad", true)],
    ["b1", reply("b1", "r2", "assistant_text")],
    ["plan", tool("plan", false, "ExitPlanMode")],
  ]);
  const order = ["think", "a1", "ok", "a2", "bad", "b1", "plan"];

  assert.deepEqual(visibleOrder(order, blocks, "zen"), ["a2", "bad", "b1", "plan"]);
  assert.deepEqual(visibleOrder(order, blocks, "zen", "a1"), ["a1", "a2", "bad", "b1", "plan"]);
});

const unrun = (id: string): Block => ({ ...text, block_id: id, run_id: null });

test("zen keeps every reply that has no run id", () => {
  const lookup = new Map<string, Block>([
    ["a", unrun("a")],
    ["b", unrun("b")],
  ]);

  assert.deepEqual(visibleOrder(["a", "b"], lookup, "zen"), ["a", "b"]);
});
