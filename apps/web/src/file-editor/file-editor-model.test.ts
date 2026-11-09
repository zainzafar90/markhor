import assert from "node:assert/strict";
import { test } from "node:test";

import {
  canSave,
  editorReducer,
  isDirty,
  overwriteWarning,
  startEditor,
  type EditorState,
  type SaveBase,
} from "./file-editor-model.ts";

const OLD: SaveBase = { text: "one\n", hash: "a".repeat(64) };
const NEWER: SaveBase = { text: "agent\n", hash: "b".repeat(64) };

function typed(state: EditorState, text: string): EditorState {
  return editorReducer(state, { type: "typed", text });
}

test("typing makes the editor dirty and typing the original back makes it clean", () => {
  const dirty = typed(startEditor(OLD), "two\n");

  assert.equal(isDirty(dirty), true);
  assert.equal(isDirty(typed(dirty, OLD.text)), false);
});

test("save is allowed only for a dirty draft that is not already saving or in conflict", () => {
  const dirty = typed(startEditor(OLD), "two\n");

  assert.equal(canSave(startEditor(OLD)), false);
  assert.equal(canSave(dirty), true);
  assert.equal(canSave(editorReducer(dirty, { type: "save_started" })), false);
  assert.equal(canSave(editorReducer(dirty, { type: "conflict" })), false);
  assert.equal(canSave(editorReducer(dirty, { type: "failed", message: "x" })), true);
});

test("a save moves the base to what was sent and keeps text typed during the save", () => {
  const saving = editorReducer(typed(startEditor(OLD), "two\n"), { type: "save_started" });
  const more = typed(saving, "two\nthree\n");
  const done = editorReducer(more, { type: "saved", sent: "two\n", hash: "c".repeat(64) });

  assert.deepEqual(done.base, { text: "two\n", hash: "c".repeat(64) });
  assert.equal(done.draft, "two\nthree\n");
  assert.equal(isDirty(done), true);
  assert.equal(done.phase.kind, "editing");
});

test("a clean editor takes a newer disk version quietly", () => {
  const next = editorReducer(startEditor(OLD), { type: "disk_seen", disk: NEWER });

  assert.deepEqual(next.base, NEWER);
  assert.equal(next.draft, NEWER.text);
  assert.equal(next.disk, null);
});

test("a dirty editor keeps its text and notes the newer disk version", () => {
  const dirty = typed(startEditor(OLD), "mine\n");
  const next = editorReducer(dirty, { type: "disk_seen", disk: NEWER });

  assert.equal(next.draft, "mine\n");
  assert.deepEqual(next.base, OLD);
  assert.deepEqual(next.disk, NEWER);
});

test("seeing the version already held changes nothing", () => {
  const dirty = typed(startEditor(OLD), "mine\n");

  assert.equal(editorReducer(dirty, { type: "disk_seen", disk: OLD }), dirty);
});

test("our own save echoed back as a disk change is not a conflict", () => {
  const saved = editorReducer(typed(startEditor(OLD), "mine\n"), {
    type: "saved",
    sent: "mine\n",
    hash: NEWER.hash,
  });

  assert.equal(editorReducer(saved, { type: "disk_seen", disk: NEWER }), saved);
});

test("restoring text made against the current file is just a dirty draft", () => {
  const next = editorReducer(startEditor(OLD), {
    type: "restored",
    text: "kept\n",
    fileChanged: false,
  });

  assert.equal(next.draft, "kept\n");
  assert.equal(next.phase.kind, "editing");
  assert.equal(canSave(next), true);
});

test("restoring text made against an older file cannot be saved over the newer one by accident", () => {
  const next = editorReducer(startEditor(OLD), {
    type: "restored",
    text: "kept\n",
    fileChanged: true,
  });

  assert.equal(next.phase.kind, "conflict");
  assert.equal(canSave(next), false);
  assert.deepEqual(next.disk, OLD);
});

test("reloading drops the draft and the conflict", () => {
  const conflicted = editorReducer(typed(startEditor(OLD), "mine\n"), { type: "conflict" });
  const next = editorReducer(conflicted, { type: "reloaded", base: NEWER });

  assert.equal(next.draft, NEWER.text);
  assert.equal(next.phase.kind, "editing");
  assert.equal(isDirty(next), false);
});

test("the overwrite warning names the device that saved", () => {
  assert.match(overwriteWarning({ kind: "device", name: "Pixel" }), /What Pixel saved is lost/);
});

test("an outside change names the agent or another program", () => {
  assert.match(overwriteWarning({ kind: "other" }), /agent or another program/);
});

test("an unknown writer never guesses", () => {
  assert.doesNotMatch(overwriteWarning(null), /agent|maybe/);
  assert.doesNotMatch(overwriteWarning(undefined), /agent|maybe/);
});
