import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { ToolFacts } from "../../contract/run/tool-facts-contract.ts";
import { imagePathOf, stepImagePaths } from "./step-image.ts";

function tool(name: string, facts: Partial<ToolFacts>, output: string | null = null): Block {
  return {
    block_id: `tool:r:${name}`,
    ordinal: 1,
    command_id: null,
    run_id: "r",
    kind: "tool",
    tool_id: "t",
    name,
    input_preview: "{}",
    input_blob_id: null,
    is_error: false,
    output_preview: output,
    blob_id: null,
    facts: { kind: "other", target: null, added: null, removed: null, ...facts },
  };
}

const read = (target: string): Block => tool("Read", { kind: "read", target });

test("only an image file read counts", () => {
  assert.equal(imagePathOf(read("/p/a.PNG")), "/p/a.PNG");
  assert.equal(imagePathOf(read("/p/a.webp")), "/p/a.webp");
  assert.equal(imagePathOf(read("/p/a.ts")), null);
  assert.equal(imagePathOf(read("/p/a.png.txt")), null);
  assert.equal(imagePathOf(tool("Bash", { kind: "command", target: "cat a.png" })), null);
});

test("a screenshot tool names its file in the result", () => {
  const shot = tool("mcp__pw__browser_take_screenshot", { kind: "mcp" }, "Saved to /p/shot.png.");

  assert.equal(imagePathOf(shot), "/p/shot.png");
  assert.equal(imagePathOf(tool("mcp__pw__browser_click", { kind: "mcp" }, "/p/x.png")), null);
});

test("pictures are distinct, in order, and at most three", () => {
  const blocks = ["a", "b", "a", "c", "d"].map((name) => read(`/p/${name}.png`));

  assert.deepEqual(stepImagePaths([read("/p/x.ts"), undefined, ...blocks]), [
    "/p/a.png",
    "/p/b.png",
    "/p/c.png",
  ]);
  assert.deepEqual(stepImagePaths([read("/p/x.ts")]), []);
});
