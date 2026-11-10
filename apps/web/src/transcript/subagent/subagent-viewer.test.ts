import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { subagentOfBlock } from "./subagent-of-block.ts";

const facts = { status: "running", steps: ["a"], tool_uses: 1 };

function tool(blockId: string, subagent: unknown): Block {
  return {
    block_id: blockId,
    kind: "tool",
    facts: { kind: "other", target: null, added: null, removed: null, subagent },
  } as unknown as Block;
}

test("facts follow the block id, not the newest row", () => {
  assert.equal(subagentOfBlock(tool("tool:r:1", facts))?.steps[0], "a");
  assert.equal(subagentOfBlock(tool("tool:r:2", undefined)), undefined);
});

test("a missing or non-tool block has no facts", () => {
  assert.equal(subagentOfBlock(undefined), undefined);
  assert.equal(
    subagentOfBlock({ block_id: "x", kind: "assistant_text" } as unknown as Block),
    undefined,
  );
});
