import assert from "node:assert/strict";
import { test } from "node:test";

import {
  clearedHistory,
  isRedoKey,
  isUndoKey,
  popFor,
  popRedoFor,
  pushEntry,
  pushRedo,
  type UndoEntry,
} from "./composer-undo.ts";

const edit: UndoEntry = { before: "hi ", caret: 3, after: "hi @a.ts " };

test("an edit is pushed and undone once", () => {
  const stack = pushEntry([], edit);
  const popped = popFor(stack, "hi @a.ts ");

  assert.deepEqual(popped?.entry, edit);
  assert.equal(popped?.stack.length, 0);
});

test("typing after the edit leaves undo to the browser", () => {
  assert.equal(popFor(pushEntry([], edit), "hi @a.ts x"), null);
});

test("no-op and duplicates add nothing", () => {
  assert.equal(pushEntry([], { before: "a", caret: 1, after: "a" }).length, 0);
  assert.equal(pushEntry(pushEntry([], edit), edit).length, 1);
});

test("removing the only mention is undoable", () => {
  const emptied = { before: "@a.ts", caret: 5, after: "" };
  const popped = popFor(pushEntry([], emptied), "");

  assert.equal(popped?.entry.before, "@a.ts");
});

test("the stack is capped", () => {
  let stack: UndoEntry[] = [];

  for (let i = 0; i < 80; i += 1) {
    stack = pushEntry(stack, { before: `${i}`, caret: 0, after: `${i}x` });
  }

  assert.equal(stack.length, 50);
});

test("undo key is Mod+Z without shift or alt", () => {
  const base = { key: "z", metaKey: true, ctrlKey: false, shiftKey: false, altKey: false };

  assert.equal(isUndoKey(base), true);
  assert.equal(isUndoKey({ ...base, shiftKey: true }), false);
  assert.equal(isUndoKey({ ...base, metaKey: false }), false);
});

test("redo replays an undone edit once, only on its before text", () => {
  const redo = pushRedo([], edit);

  assert.equal(popRedoFor(redo, "hi x"), null);
  assert.equal(popRedoFor([], "hi "), null);

  const popped = popRedoFor(redo, "hi ");

  assert.deepEqual(popped?.entry, edit);
  assert.equal(popped?.stack.length, 0);
});

test("redo key is Mod+Shift+Z, and Ctrl+Y off macOS", () => {
  const z = { key: "Z", metaKey: true, ctrlKey: false, shiftKey: true, altKey: false };
  const y = { key: "y", metaKey: false, ctrlKey: true, shiftKey: false, altKey: false };

  assert.equal(isRedoKey(z, "MacIntel"), true);
  assert.equal(isRedoKey({ ...z, shiftKey: false }, "MacIntel"), false);
  assert.equal(isRedoKey(y, "Win32"), true);
  assert.equal(isRedoKey(y, "MacIntel"), false);
  assert.equal(isRedoKey({ ...y, altKey: true }, "Win32"), false);
});

test("clearing history leaves nothing to undo or redo", () => {
  const { undo, redo } = clearedHistory();

  assert.equal(popFor(undo, "hi @a.ts "), null);
  assert.equal(redo.length, 0);
});
