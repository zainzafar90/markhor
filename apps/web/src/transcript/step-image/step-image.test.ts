import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { ToolFacts } from "../../contract/run/tool-facts-contract.ts";
import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import { imagePathOf, stepImages, stepImagesOf, type StepImage } from "./step-image.ts";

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

const paths = (images: readonly StepImage[]): (string | null)[] =>
  images.map((image) => (image.kind === "path" ? image.path : null));

function kept(id: string): AttachmentRef {
  return {
    attachment_id: id,
    name: "tool-image-1.png",
    mime: "image/png",
    kind: "image",
    size: 10,
    width: null,
    height: null,
    thumbnail: false,
  };
}

const withImages = (block: Block, ...ids: string[]): Block =>
  block.kind === "tool" ? { ...block, images: ids.map(kept) } : block;

test("pictures are distinct, in order, and at most three", () => {
  const blocks = ["a", "b", "a", "c", "d"].map((name) => read(`/p/${name}.png`));

  assert.deepEqual(paths(stepImages([read("/p/x.ts"), undefined, ...blocks])), [
    "/p/a.png",
    "/p/b.png",
    "/p/c.png",
  ]);
  assert.deepEqual(stepImages([read("/p/x.ts")]), []);
});

test("a kept image comes before the path read", () => {
  const block = withImages(read("/tmp/shot.png"), "k1");

  assert.deepEqual(stepImagesOf(block), [{ kind: "kept", ref: kept("k1") }]);
});

test("a block with no kept image falls back to its path", () => {
  assert.deepEqual(stepImagesOf(read("/tmp/shot.png")), [{ kind: "path", path: "/tmp/shot.png" }]);
  assert.deepEqual(stepImagesOf(withImages(read("/tmp/shot.png"))), [
    { kind: "path", path: "/tmp/shot.png" },
  ]);
});

test("a kept image shows even when the read was not an image path", () => {
  assert.equal(stepImagesOf(withImages(read("/p/a.ts"), "k1")).length, 1);
  assert.deepEqual(stepImagesOf(undefined), []);
});

test("kept images are distinct by id and capped at three", () => {
  const block = withImages(read("/p/a.png"), "k1", "k2", "k1", "k3", "k4");
  const found = stepImages([block]);

  assert.deepEqual(
    found.map((image) => (image.kind === "kept" ? image.ref.attachment_id : null)),
    ["k1", "k2", "k3"],
  );
});
