import assert from "node:assert/strict";
import { test } from "node:test";

import { patchLines } from "../git/diff-patch.ts";
import { splitRows } from "../git/diff-view/diff-split.ts";
import { rangeComment } from "./reply-comment-range.ts";

const PATCH = ["@@ -10,3 +10,4 @@", " keep", "-old", "+new", "+extra", " tail"].join("\n");
const lines = patchLines(PATCH);

test("a range of changed lines is quoted with +, - and space marks", () => {
  const out = rangeComment(lines, 2, 4);

  assert.equal(out?.quote, "- old\n+ new\n+ extra");
});

test("the path range uses new line numbers where a line has one", () => {
  const out = rangeComment(lines, 1, 4);

  assert.deepEqual([out?.from, out?.to], [10, 12]);
});

test("a deleted-only range falls back to the old line numbers", () => {
  const out = rangeComment(lines, 2, 2);

  assert.deepEqual([out?.from, out?.to], [11, 11]);
});

test("a range picked backwards gives the same result", () => {
  assert.deepEqual(rangeComment(lines, 4, 1), rangeComment(lines, 1, 4));
});

test("hunk headers alone are not a quotable range", () => {
  assert.equal(rangeComment(lines, 0, 0), null);
});

test("a hunk header inside a range is left out of the quote", () => {
  assert.equal(rangeComment(lines, 0, 1)?.quote, "  keep");
});

const SPLIT_PATCH = ["@@ -20,3 +10,3 @@", " keep", "-gone", "+made", "+extra", " tail"].join("\n");
const splitLines = patchLines(SPLIT_PATCH);
const rows = splitRows(splitLines, new Set());

function span(index: number | null): [number | undefined, number | undefined] {
  const out = index === null ? null : rangeComment(splitLines, index, index);

  return [out?.from, out?.to];
}

test("left side of a changed pair anchors to the old line number", () => {
  assert.deepEqual(rows[2], { kind: "pair", left: 2, right: 3 });
  assert.deepEqual(span(2), [21, 21]);
});

test("right side of a changed pair anchors to the new line number", () => {
  assert.deepEqual(span(3), [11, 11]);
});

test("a line on one side only anchors on its own side", () => {
  assert.deepEqual(rows[3], { kind: "pair", left: null, right: 4 });
  assert.deepEqual(span(4), [12, 12]);
});

test("a range over a changed pair stays in new line numbers", () => {
  const out = rangeComment(splitLines, 2, 3);

  assert.deepEqual([out?.from, out?.to], [11, 11]);
});
