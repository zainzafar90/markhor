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
  assert.equal(toolDisplaySetting.parse("zen"), "all");
});
