import assert from "node:assert/strict";
import { test } from "node:test";

import { HIGHLIGHT_LIMIT_CHARS, plainLines } from "../markdown/code/markdown-highlight.ts";
import { lineCountOf, lineOffsets, textSlice } from "./file-line-offsets.ts";
import { isPlainText } from "./file-viewer-plain.ts";

const SAMPLES = ["", "one", "a\nb", "a\nb\n", "\n\n", "x\n\ny\nz\n"];

test("the line count matches what the line splitter makes, trailing newline included", () => {
  for (const text of SAMPLES) {
    assert.equal(lineCountOf(text), plainLines(text).length, JSON.stringify(text));
  }
});

test("slices of every line range rejoin to the exact text", () => {
  for (const text of SAMPLES) {
    const total = lineCountOf(text);

    for (let cut = 0; cut <= total; cut += 1) {
      assert.equal(textSlice(text, 0, cut) + textSlice(text, cut, total), text);
    }
  }
});

test("a slice keeps the break after its last line", () => {
  assert.equal(textSlice("a\nb\nc\nd", 1, 3), "b\nc\n");
  assert.equal(textSlice("a\nb\nc\nd", 3, 4), "d");
});

test("the offsets are computed once per text", () => {
  const text = "a\nb\nc";

  assert.equal(lineOffsets(text), lineOffsets(text));
  assert.notEqual(lineOffsets(text), lineOffsets("a\nb"));
});

test("a big file and a file with no known grammar stay plain, a small code file does not", () => {
  assert.equal(isPlainText("x".repeat(HIGHLIGHT_LIMIT_CHARS + 1), "ts"), true);
  assert.equal(isPlainText("const a = 1;", "nope"), true);
  assert.equal(isPlainText("const a = 1;", null), true);
  assert.equal(isPlainText("const a = 1;", "typescript"), false);
});
