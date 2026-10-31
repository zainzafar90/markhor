import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrFile } from "../../contract/git/pull-request-detail-contract.ts";
import { prFileAsDiff, prPatchWanted } from "./pr-files-model.ts";

function file(over: Partial<PrFile> = {}): PrFile {
  return {
    path: "a.ts",
    old_path: null,
    status: "modified",
    additions: 1,
    deletions: 2,
    binary: false,
    too_large: false,
    ...over,
  };
}

test("an open file near the screen asks for its patch", () => {
  assert.equal(prPatchWanted({ open: true, visible: true }, file()), true);
  assert.equal(prPatchWanted({ open: false, visible: true }, file()), false);
  assert.equal(prPatchWanted({ open: true, visible: false }, file()), false);
});

test("a binary or too large file never asks, the list already says what it is", () => {
  assert.equal(prPatchWanted({ open: true, visible: true }, file({ binary: true })), false);
  assert.equal(prPatchWanted({ open: true, visible: true }, file({ too_large: true })), false);
});

test("until a patch loads the file shows an empty one, a binary file shows binary", () => {
  assert.deepEqual(prFileAsDiff(file(), null).patch, { kind: "text", text: "" });
  assert.deepEqual(prFileAsDiff(file({ binary: true }), null).patch, { kind: "binary" });
  assert.deepEqual(prFileAsDiff(file(), { kind: "text", text: "@@" }).patch, {
    kind: "text",
    text: "@@",
  });
});
