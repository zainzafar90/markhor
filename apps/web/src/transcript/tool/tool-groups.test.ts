import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { groupSlots } from "./tool-groups.ts";
import { summarizeTools } from "./tool-summary.ts";

function tool(name: string, input = "", isError = false): Block {
  return {
    block_id: `tool:r:${name}:${input}`,
    ordinal: 1,
    command_id: null,
    run_id: "r",
    kind: "tool",
    tool_id: name,
    name,
    input_preview: input,
    input_blob_id: null,
    is_error: isError,
    output_preview: null,
    blob_id: null,
  };
}

const thinking: Block = {
  block_id: "rsn:r:0",
  ordinal: 1,
  command_id: null,
  run_id: "r",
  kind: "reasoning",
  text: "",
};

test("consecutive tool and thinking rows fold under the first, so one line stands for them", () => {
  const slots = groupSlots(["cmd:a", "rsn:r:0", "tool:r:1", "tool:r:2", "txt:r:0", "run:r"]);

  assert.deepEqual(slots.get("rsn:r:0"), {
    kind: "head",
    members: ["rsn:r:0", "tool:r:1", "tool:r:2"],
    atEnd: false,
  });
  assert.deepEqual(slots.get("tool:r:2"), { kind: "member", head: "rsn:r:0" });
  assert.equal(slots.get("txt:r:0"), undefined);
});

test("a lone tool row keeps its own row, since folding one saves nothing", () => {
  const slots = groupSlots(["cmd:a", "tool:r:1", "txt:r:0", "tool:r:2"]);

  assert.equal(slots.size, 0);
});

test("a group at the end of the order is marked, so a live run can shimmer it", () => {
  const slots = groupSlots(["cmd:a", "tool:r:1", "tool:r:2"]);

  assert.deepEqual(slots.get("tool:r:1"), {
    kind: "head",
    members: ["tool:r:1", "tool:r:2"],
    atEnd: true,
  });
});

test("the summary counts each kind of work across harnesses", () => {
  const blocks = [
    thinking,
    tool("Bash"),
    tool("commandExecution"),
    tool("Edit", '{"file_path":"a.ts"}'),
    tool("Write", '{"file_path":"a.ts"}'),
    tool("apply_patch", "{}"),
  ];

  assert.equal(summarizeTools(blocks), "Ran 2 commands, edited 1 file, made 1 edit");
});

test("unknown tools count as tools and failures always show", () => {
  const blocks = [tool("Read"), tool("mcp__x", "", true), undefined];

  assert.equal(summarizeTools(blocks), "Read 1 file, used a tool, 1 failed");
});

test("every kind is named and failures come last", () => {
  const blocks = [tool("Read"), tool("Glob"), tool("Grep"), tool("mcp__x", "", true)];

  assert.equal(summarizeTools(blocks), "Read 1 file, searched 2 times, used a tool, 1 failed");
});
