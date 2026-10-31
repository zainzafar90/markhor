import assert from "node:assert/strict";
import { test } from "node:test";

import { READ_ONLY_REASONS } from "../contract/workspace/folder-files-contract.ts";
import { editNote, canEdit } from "./file-editor-reason.ts";

test("every read-only reason has its own plain words", () => {
  const notes = READ_ONLY_REASONS.map((reason) => editNote({ kind: "read_only", reason }));

  assert.ok(notes.every((note) => typeof note === "string" && note.length > 10));
  assert.equal(new Set(notes).size, READ_ONLY_REASONS.length);
});

test("an editable file needs no note and can be edited", () => {
  assert.equal(editNote({ kind: "editable" }), null);
  assert.equal(canEdit({ kind: "editable" }, "text"), true);
});

test("a read-only file and an image cannot be edited", () => {
  assert.equal(canEdit({ kind: "read_only", reason: "binary" }, "text"), false);
  assert.equal(canEdit({ kind: "editable" }, "image"), false);
});

test("markdown can be edited as source", () => {
  assert.equal(canEdit({ kind: "editable" }, "markdown"), true);
});
