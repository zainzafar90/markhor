import assert from "node:assert/strict";
import { test } from "node:test";

import { patchLines } from "../diff-patch.ts";
import { splitRows } from "./diff-split.ts";

test("hunks span, changes pair by position, extras sit alone", () => {
  const lines = patchLines("@@ -1,2 +1,3 @@\n a\n-b\n+B\n+C\n d\n");

  assert.deepEqual(splitRows(lines, new Set()), [
    { kind: "full", index: 0 },
    { kind: "pair", left: 1, right: 1 },
    { kind: "pair", left: 2, right: 3 },
    { kind: "pair", left: null, right: 4 },
    { kind: "pair", left: 5, right: 5 },
  ]);
});

test("hidden lines leave no row", () => {
  const lines = patchLines("@@ -1 +1 @@\n-b\n+B\n");

  assert.deepEqual(splitRows(lines, new Set([1])), [
    { kind: "full", index: 0 },
    { kind: "pair", left: null, right: 2 },
  ]);
});
