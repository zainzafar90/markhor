import assert from "node:assert/strict";
import { test } from "node:test";

import type { DiffFile } from "../contract/git/git-contract.ts";
import { splitPath, todoRingStatus, topChanges } from "./details-model.ts";

function file(path: string, additions: number | null, deletions: number | null): DiffFile {
  return {
    path,
    old_path: null,
    status: "modified",
    additions,
    deletions,
    patch: { kind: "binary" },
  };
}

test("top changes keep the two biggest files and count the rest", () => {
  const files = [file("a", 1, 1), file("b", 30, 2), file("c", 9, 0), file("d", null, null)];
  const { shown, more } = topChanges(files);

  assert.deepEqual(
    shown.map((each) => each.path),
    ["b", "c"],
  );
  assert.equal(more, 2);
  assert.deepEqual(topChanges([]), { shown: [], more: 0 });
});

test("a path splits into folder and name", () => {
  assert.deepEqual(splitPath("src/deck/deck.tsx"), { dir: "src/deck/", name: "deck.tsx" });
  assert.deepEqual(splitPath("README.md"), { dir: "", name: "README.md" });
});

test("to-do statuses map to ring statuses", () => {
  assert.equal(todoRingStatus("pending"), "queued");
  assert.equal(todoRingStatus("in_progress"), "working");
  assert.equal(todoRingStatus("completed"), "done");
});
