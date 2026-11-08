import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { createActivityIndex } from "./activity-index.ts";

function thought(n: number, text: string): Block {
  return {
    block_id: `rsn:a:${n}`,
    ordinal: n,
    command_id: null,
    run_id: "a",
    kind: "reasoning",
    text,
  };
}

function runningTool(n: number): Block {
  return {
    block_id: `tool:a:${n}`,
    ordinal: n,
    command_id: null,
    run_id: "a",
    kind: "tool",
    tool_id: `t${n}`,
    name: "Bash",
    input_preview: "{}",
    input_blob_id: null,
    is_error: null,
    output_preview: null,
    blob_id: null,
  };
}

test("an unchanged thought is not read again when another block changes", () => {
  const index = createActivityIndex();

  index.remember(thought(2, "first line\nsecond line"));
  index.remember(runningTool(1));

  const before = index.read("a").thought;

  index.remember(runningTool(1));

  assert.equal(index.read("a").thought, before);
});

test("clearing drops the remembered thought", () => {
  const index = createActivityIndex();

  index.remember(thought(2, "old\nthought"));

  const before = index.read("a").thought;

  index.clear();
  index.remember(thought(2, "old\nthought"));

  assert.notEqual(index.read("a").thought, before);
});

test("a longer thought is read again and still hides secrets", () => {
  const index = createActivityIndex();

  index.remember(thought(2, "note"));
  index.remember(thought(2, "note\nkey is sk-ant-abcdefghijklmnopqrstuvwxyz ok"));

  const lines = index.read("a").thought;

  assert.equal(lines.length, 2);
  assert.ok(!lines.join(" ").includes("sk-ant-abc"));
});
