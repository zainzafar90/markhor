import assert from "node:assert/strict";
import { test } from "node:test";

import { fenceAtCaret, validLanguage, withFenceLanguage } from "./fence-language.ts";

const TEXT = "intro\n```ts\nlet a = 1;\n```\nafter";

test("inside a block finds the opening fence and language", () => {
  const fence = fenceAtCaret(TEXT, TEXT.indexOf("let"));

  assert.equal(fence?.language, "ts");
  assert.equal(fence?.lineStart, 6);
});

test("the opening and closing lines count as inside", () => {
  assert.ok(fenceAtCaret(TEXT, 8));
  assert.ok(fenceAtCaret(TEXT, TEXT.indexOf("```\nafter") + 1));
});

test("outside a block finds nothing", () => {
  assert.equal(fenceAtCaret(TEXT, 2), null);
  assert.equal(fenceAtCaret(TEXT, TEXT.length), null);
});

test("an unclosed block holds the rest of the text", () => {
  const text = "```\nrun";

  assert.equal(fenceAtCaret(text, text.length)?.language, "");
});

test("writes the info string, keeping marker and body", () => {
  const fence = fenceAtCaret(TEXT, TEXT.indexOf("let"));

  assert.ok(fence);
  assert.equal(withFenceLanguage(TEXT, fence, "rust"), "intro\n```rust\nlet a = 1;\n```\nafter");
  assert.equal(withFenceLanguage(TEXT, fence, ""), "intro\n```\nlet a = 1;\n```\nafter");
});

test("language names refuse spaces and fences", () => {
  assert.equal(validLanguage("c++"), true);
  assert.equal(validLanguage("a b"), false);
  assert.equal(validLanguage("`x"), false);
});
