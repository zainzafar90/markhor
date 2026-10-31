import assert from "node:assert/strict";
import { test } from "node:test";

import { patchLines } from "../../git/diff-patch.ts";
import { reviewAnchor } from "./pr-review-lines.ts";

const PATCH = ["@@ -10,3 +10,4 @@", " keep", "-old", "+new", "+extra", " tail"].join("\n");
const lines = patchLines(PATCH);

test("an added line is commented on the right side at its new number", () => {
  assert.deepEqual(reviewAnchor(lines, 3, 3), { line: 11, start_line: null, side: "right" });
});

test("a deleted line is commented on the left side at its old number", () => {
  assert.deepEqual(reviewAnchor(lines, 2, 2), { line: 11, start_line: null, side: "left" });
});

test("a context line is commented on the right side because GitHub numbers it there", () => {
  assert.deepEqual(reviewAnchor(lines, 1, 1), { line: 10, start_line: null, side: "right" });
});

test("a range sets start_line to its first line on the chosen side", () => {
  assert.deepEqual(reviewAnchor(lines, 1, 4), { line: 12, start_line: 10, side: "right" });
});

test("a range picked bottom to top reads the same as top to bottom", () => {
  assert.deepEqual(reviewAnchor(lines, 4, 1), reviewAnchor(lines, 1, 4));
});

test("a range ending on a deleted line counts old numbers only", () => {
  assert.deepEqual(reviewAnchor(lines, 1, 2), { line: 11, start_line: 10, side: "left" });
});

test("a hunk header alone cannot be commented on", () => {
  assert.equal(reviewAnchor(lines, 0, 0), null);
});
