import assert from "node:assert/strict";
import { test } from "node:test";

import { patchLines } from "../../diff-patch.ts";
import { survivingLine } from "./diff-old-line.ts";

const PATCH = "@@ -1,4 +1,3 @@\n a\n-b\n-c\n d\n+e\n";

test("removed row maps to the next surviving line", () => {
  const lines = patchLines(PATCH);

  assert.equal(survivingLine(lines, 2), 2);
  assert.equal(survivingLine(lines, 3), 2);
});

test("context row keeps its new number", () => {
  assert.equal(survivingLine(patchLines(PATCH), 1), 1);
});

test("removed tail falls back to the previous line", () => {
  assert.equal(survivingLine(patchLines("@@ -1,2 +1,1 @@\n a\n-b\n"), 2), 1);
});

test("fully removed file opens at the top", () => {
  assert.equal(survivingLine(patchLines("@@ -1,2 +0,0 @@\n-a\n-b\n"), 1), null);
});

test("does not cross a hunk", () => {
  const lines = patchLines("@@ -1,1 +0,0 @@\n-a\n@@ -9,1 +9,1 @@\n z\n");

  assert.equal(survivingLine(lines, 1), null);
});
