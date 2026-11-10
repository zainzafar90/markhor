import assert from "node:assert/strict";
import { test } from "node:test";

import { patchLines } from "../diff-patch.ts";
import { carriedBy, ignoreWhitespace } from "./diff-whitespace.ts";

const PATCH = ["@@ -1,3 +1,3 @@", " a", "-  b", "-c", "+b", "+d", " e", ""].join("\n");

test("indent-only pairs fold into context; real changes stay", () => {
  const lines = patchLines(PATCH);
  const view = ignoreWhitespace(lines);

  assert.equal(view.lines.length, lines.length);
  assert.deepEqual([...view.hidden], [2]);
  assert.deepEqual(view.lines[4], { kind: "context", text: "b", oldNo: 2, newNo: 2 });
  assert.equal(view.lines[3]?.kind, "del");
  assert.equal(view.lines[5]?.kind, "add");
});

test("a patch with no whitespace-only pairs is unchanged", () => {
  const lines = patchLines("@@ -1 +1 @@\n-a\n+b\n");

  assert.deepEqual(ignoreWhitespace(lines), { lines, hidden: new Set() });
});

test("a hidden row's notes move to the context row that replaced it", () => {
  const lines = patchLines(PATCH);
  const view = ignoreWhitespace(lines);

  assert.deepEqual([...carriedBy(lines, view.hidden)], [[4, [2]]]);
});
