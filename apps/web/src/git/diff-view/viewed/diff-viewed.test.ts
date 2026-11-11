import assert from "node:assert/strict";
import { test } from "node:test";

import type { DiffFile } from "../../../contract/git/git-contract.ts";
import { currentMarks, diffViewedKey, fileMark } from "./diff-viewed.ts";

function file(path: string, text: string): DiffFile {
  return {
    path,
    old_path: null,
    status: "modified",
    additions: 1,
    deletions: 0,
    patch: { kind: "text", text },
  };
}

test("a mark clears when the patch changes", () => {
  const before = file("a.ts", "+one");
  const marks = new Set([fileMark(before)]);

  assert.equal(currentMarks(marks, [before]).size, 1);
  assert.equal(currentMarks(marks, [file("a.ts", "+two")]).size, 0);
  assert.equal(currentMarks(marks, []).size, 0);
});

test("key is per conversation and apart from the PR key", () => {
  assert.equal(diffViewedKey("c1"), "markhor.diff-viewed.c1");
});
