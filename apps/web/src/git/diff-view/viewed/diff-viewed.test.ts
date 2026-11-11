import assert from "node:assert/strict";
import { test } from "node:test";

import type { DiffFile } from "../../../contract/git/git-contract.ts";
import { currentMarks, diffViewedKey, fileMark, sessionAt } from "./diff-viewed.ts";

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
  const marks = new Set([fileMark(before) ?? ""]);

  assert.equal(currentMarks(marks, [before]).size, 1);
  assert.equal(currentMarks(marks, [file("a.ts", "+two")]).size, 0);
  assert.equal(currentMarks(marks, []).size, 0);
});

test("non-text files get no persistent mark", () => {
  const bin = { ...file("a.png", ""), patch: { kind: "binary" } } as DiffFile;
  const big = { ...file("b.ts", ""), patch: { kind: "too_large", bytes: 9 } } as DiffFile;

  assert.equal(fileMark(bin), null);
  assert.equal(fileMark(big), null);
  assert.equal(currentMarks(new Set(["a.png\0modified\0binary"]), [bin]).size, 0);
});

test("key is per conversation and apart from the PR key", () => {
  assert.equal(diffViewedKey("c1"), "markhor.diff-viewed.c1");
});

test("temporary marks reset when a fetch lands new data", () => {
  const bin = { ...file("a.png", ""), patch: { kind: "binary" } } as DiffFile;
  const state = { revision: 1, marks: new Set([bin]) };

  assert.equal(sessionAt(state, 1), state);
  assert.equal(sessionAt(state, 2).marks.size, 0);
  assert.equal(sessionAt(state, 2).revision, 2);
});
