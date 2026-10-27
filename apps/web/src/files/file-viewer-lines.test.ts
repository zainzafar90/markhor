import assert from "node:assert/strict";
import { test } from "node:test";

import type { FileRef } from "../file-links/file-link-scan.ts";
import {
  editorRef,
  hitRange,
  hitSeparators,
  lineNote,
  positionLabel,
  viewerProps,
} from "./file-viewer-lines.ts";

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

test("the highlight keeps the newline on both sides so no lines join", () => {
  const lines = ["one", "two", "three"];
  const show = (line: number): string => {
    const range = hitRange(lines.length, line, null);

    assert.ok(range);

    const gaps = hitSeparators(lines.length, range);

    return [
      lines.slice(0, range.first).join("\n"),
      gaps.before ? "\n" : "",
      lines.slice(range.first, range.last + 1).join("\n"),
      gaps.after ? "\n" : "",
      lines.slice(range.last + 1).join("\n"),
    ].join("");
  };

  for (const line of [1, 2, 3]) {
    assert.equal(show(line), "one\ntwo\nthree", `line ${line}`);
  }
});

test("a range over the whole file adds no separator", () => {
  assert.deepEqual(hitSeparators(3, { first: 0, last: 2 }), { before: false, after: false });
});

test("a link from a reference root opens the viewer on that root", () => {
  const ref: FileRef = { path: "a.md", line: null, endLine: null, column: null, rootId: "ref-1" };

  assert.equal(viewerProps(ref).rootId, "ref-1");
  assert.equal(viewerProps({ ...ref, rootId: undefined }).rootId, null);
});

test("the column survives from the link to the viewer to the editor", () => {
  const ref: FileRef = { path: "src/a.ts", line: 12, endLine: null, column: 5 };

  assert.deepEqual(editorRef(viewerProps(ref)), ref);
  assert.deepEqual(editorRef({ path: "a.ts" }), {
    path: "a.ts",
    line: null,
    endLine: null,
    column: null,
  });
});
