import assert from "node:assert/strict";
import { test } from "node:test";

import { hitRange, lineNote, positionLabel } from "./file-viewer-lines.ts";

test("a line inside the file gives a zero-based range of one line", () => {
  assert.deepEqual(hitRange(50, 12, null), { first: 11, last: 11 });
});

test("a range is clamped to the lines that exist", () => {
  assert.deepEqual(hitRange(50, 40, 90), { first: 39, last: 49 });
  assert.deepEqual(hitRange(50, 20, 10), { first: 19, last: 19 });
});

test("no line, or a line past the end, highlights nothing", () => {
  assert.equal(hitRange(50, null, null), null);
  assert.equal(hitRange(50, 51, null), null);
  assert.equal(hitRange(0, 1, null), null);
});

test("a line past a cut-off view says to use the editor", () => {
  assert.equal(lineNote(40_000, 12_000, true), "Line 40,000 is past what's shown. Open in editor.");
});

test("a line past the end of a whole file says the file is shorter", () => {
  assert.equal(lineNote(90, 50, false), "This file has 50 lines; line 90 is past the end.");
});

test("a line that is shown needs no note", () => {
  assert.equal(lineNote(12, 50, false), null);
  assert.equal(lineNote(null, 50, true), null);
});

test("the position reads as a line or a range", () => {
  assert.equal(positionLabel(12, null), "Line 12");
  assert.equal(positionLabel(12, 20), "Lines 12–20");
  assert.equal(positionLabel(12, 12), "Line 12");
  assert.equal(positionLabel(null, null), null);
});
