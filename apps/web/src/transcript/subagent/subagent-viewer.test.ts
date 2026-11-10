import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { SubagentFacts } from "../../contract/subagent/subagent-facts-contract.ts";
import { subagentOfBlock } from "./subagent-of-block.ts";

const facts: SubagentFacts = { status: "running", steps: ["a"], tool_uses: 1, total_tokens: 0 };

const base = { ordinal: 1, command_id: null, run_id: null };

function tool(blockId: string, subagent: SubagentFacts | undefined): Block {
  return {
    ...base,
    block_id: blockId,
    kind: "tool",
    tool_id: "t",
    name: "Agent",
    input_preview: "{}",
    input_blob_id: null,
    is_error: null,
    output_preview: null,
    blob_id: null,
    facts: { kind: "other", target: null, added: null, removed: null, subagent },
  };
}

test("facts follow the block id, not the newest row", () => {
  assert.equal(subagentOfBlock(tool("tool:r:1", facts))?.steps[0], "a");
  assert.equal(subagentOfBlock(tool("tool:r:2", undefined)), undefined);
});

test("a missing or non-tool block has no facts", () => {
  assert.equal(subagentOfBlock(undefined), undefined);
  assert.equal(
    subagentOfBlock({ ...base, block_id: "x", kind: "assistant_text", text: "hi" }),
    undefined,
  );
});
