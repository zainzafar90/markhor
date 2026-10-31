import assert from "node:assert/strict";
import { test } from "node:test";

import type { TurnFile } from "../contract/git/turn-patch-contract.ts";
import { openAtFirstCounts } from "./diff-summary.ts";
import { patchWanted, tooLargeNotice, withPatch } from "./turn-patch-want.ts";

function file(path: string, over: Partial<TurnFile> = {}): TurnFile {
  return {
    path,
    old_path: null,
    status: "modified",
    additions: 1,
    deletions: 1,
    binary: false,
    too_large: false,
    ...over,
  };
}

test("a patch is wanted only for an open file that is on screen", () => {
  assert.equal(patchWanted({ open: true, visible: true }, file("a")), true);
  assert.equal(patchWanted({ open: false, visible: true }, file("a")), false);
  assert.equal(patchWanted({ open: true, visible: false }, file("a")), false);
});

test("a binary file never asks, the list already says what it is", () => {
  const binary = file("logo.png", { binary: true, additions: null, deletions: null });

  assert.equal(patchWanted({ open: true, visible: true }, binary), false);
  assert.deepEqual(withPatch(binary, null).patch, { kind: "binary" });
});

test("until the patch arrives the file shows an empty patch, then the real one", () => {
  const text = { kind: "text", text: "@@ -1 +1 @@\n-a\n+b\n" } as const;

  assert.deepEqual(withPatch(file("a"), null).patch, { kind: "text", text: "" });
  assert.deepEqual(withPatch(file("a"), text).patch, text);
});

test("the first files open by their line counts, so no patch is needed to choose", () => {
  const big = file("big", { additions: 1_400, deletions: 200 });
  const files = [file("a", { additions: 10, deletions: 0 }), big, file("c")];

  assert.deepEqual([...openAtFirstCounts(files)], ["a"]);
  assert.deepEqual([...openAtFirstCounts([big, file("c")])], ["big"]);
});

test("a diff of nothing but small files opens them all", () => {
  assert.equal(openAtFirstCounts([file("a"), file("b"), file("c")]).size, 3);
});

test("the too-large notice counts only flagged files and says nothing at zero", () => {
  assert.equal(tooLargeNotice([file("a")]), null);
  assert.match(tooLargeNotice([file("a", { too_large: true })]) ?? "", /^1 file is too large/);
  assert.match(
    tooLargeNotice([file("a", { too_large: true }), file("b", { too_large: true })]) ?? "",
    /^2 files are too large/,
  );
});
