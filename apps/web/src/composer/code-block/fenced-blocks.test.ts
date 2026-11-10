import assert from "node:assert/strict";
import { test } from "node:test";

import { fencedBlocks, MAX_PREVIEW_BLOCKS } from "./fenced-blocks.ts";

test("a closed block keeps its language and body", () => {
  const [block] = fencedBlocks("hi\n```ts\nlet a = 1;\nlet b = 2;\n```\nbye");

  assert.equal(block?.language, "ts");
  assert.equal(block?.code, "let a = 1;\nlet b = 2;");
  assert.equal(block?.start, 3);
});

test("an unclosed block is not previewed", () => {
  assert.deepEqual(fencedBlocks("```ts\nlet a = 1;"), []);
});

test("a longer marker is only closed by an equal or longer one", () => {
  const [block] = fencedBlocks("````\n```\ninner\n```\n````");

  assert.equal(block?.code, "```\ninner\n```");
});

test("previews are capped", () => {
  const text = "```\na\n```\n".repeat(MAX_PREVIEW_BLOCKS + 2);

  assert.equal(fencedBlocks(text).length, MAX_PREVIEW_BLOCKS);
});
