import assert from "node:assert/strict";
import { test } from "node:test";

import { findSpans, MAX_SPANS_PER_LINE, positionLabel, stepIndex } from "./diff-find-match.ts";

test("spans are literal, case-insensitive and non-overlapping", () => {
  assert.deepEqual(findSpans("Foo foo FOO", "foo"), [
    { start: 0, end: 3 },
    { start: 4, end: 7 },
    { start: 8, end: 11 },
  ]);
  assert.equal(findSpans("aaaa", "aa").length, 2);
});

test("regex characters match as text", () => {
  assert.deepEqual(findSpans("a.b a*b", ".*"), []);
  assert.deepEqual(findSpans("a(b)", "(b)"), [{ start: 1, end: 4 }]);
});

test("an empty query matches nothing and a line is capped", () => {
  assert.deepEqual(findSpans("abc", ""), []);
  assert.equal(findSpans("a".repeat(1000), "a").length, MAX_SPANS_PER_LINE);
});

test("stepping wraps both ways", () => {
  assert.equal(stepIndex(-1, 3, 1), 0);
  assert.equal(stepIndex(-1, 3, -1), 2);
  assert.equal(stepIndex(2, 3, 1), 0);
  assert.equal(stepIndex(0, 3, -1), 2);
  assert.equal(stepIndex(0, 0, 1), -1);
});

test("the label reads count, none, or nothing", () => {
  assert.equal(positionLabel(1, 4, "x"), "2 of 4");
  assert.equal(positionLabel(-1, 0, "x"), "No matches");
  assert.equal(positionLabel(-1, 0, ""), "");
});
