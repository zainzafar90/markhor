import assert from "node:assert/strict";
import { test } from "node:test";

import { HIGHLIGHT_LIMIT_CHARS, plainLines } from "../markdown/code/markdown-highlight.ts";
import { isPlainText, lineCountOf, splitAtLines } from "./file-viewer-plain.ts";

const SAMPLES = ["", "one", "a\nb", "a\nb\n", "\n\n", "x\n\ny\nz\n"];

test("the line count matches what the line splitter makes, trailing newline included", () => {
  for (const text of SAMPLES) {
    assert.equal(lineCountOf(text), plainLines(text).length, JSON.stringify(text));
  }
});

test("the three parts always rejoin to the exact text", () => {
  for (const text of SAMPLES) {
    const total = lineCountOf(text);

    for (let first = 0; first < total; first += 1) {
      for (let last = first; last < total; last += 1) {
        const { before, hit, after } = splitAtLines(text, { first, last });

        assert.equal(before + hit + after, text, `${JSON.stringify(text)} ${first}-${last}`);
      }
    }
  }
});

test("the hit holds exactly the lines asked for, without the break after them", () => {
  const text = "a\nb\nc\nd";

  assert.deepEqual(splitAtLines(text, { first: 1, last: 2 }), {
    before: "a\n",
    hit: "b\nc",
    after: "\nd",
  });
  assert.deepEqual(splitAtLines(text, { first: 0, last: 0 }), {
    before: "",
    hit: "a",
    after: "\nb\nc\nd",
  });
  assert.deepEqual(splitAtLines(text, { first: 3, last: 3 }), {
    before: "a\nb\nc\n",
    hit: "d",
    after: "",
  });
});

test("a big file and a file with no known grammar stay plain, a small code file does not", () => {
  assert.equal(isPlainText("x".repeat(HIGHLIGHT_LIMIT_CHARS + 1), "ts"), true);
  assert.equal(isPlainText("const a = 1;", "nope"), true);
  assert.equal(isPlainText("const a = 1;", null), true);
  assert.equal(isPlainText("const a = 1;", "typescript"), false);
});
