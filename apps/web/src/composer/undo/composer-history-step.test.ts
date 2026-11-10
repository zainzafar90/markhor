import assert from "node:assert/strict";
import { test } from "node:test";

import { historyStep } from "./composer-history-step.ts";
import { pushEntry, type UndoEntry } from "./composer-undo.ts";

const edit: UndoEntry = { before: "hi ", caret: 3, after: "hi @a.ts " };
const undoKey = { key: "z", metaKey: true, ctrlKey: false, shiftKey: false, altKey: false };
const redoKey = { ...undoKey, shiftKey: true };

test("undo then redo returns to the edit", () => {
  const stacks = { undo: pushEntry([], edit), redo: [] };
  const undone = historyStep(stacks, edit.after, undoKey, "MacIntel");

  assert.equal(undone?.text, "hi ");
  assert.equal(undone?.caret, 3);

  const redone = historyStep(undone ?? stacks, "hi ", redoKey, "MacIntel");

  assert.equal(redone?.text, edit.after);
  assert.equal(redone?.undo.length, 1);
  assert.equal(redone?.redo.length, 0);
});

test("redo does nothing once the text moved on", () => {
  const undone = historyStep({ undo: pushEntry([], edit), redo: [] }, edit.after, undoKey, "Win32");

  assert.equal(historyStep(undone ?? { undo: [], redo: [] }, "hi typed", redoKey, "Win32"), null);
});

test("undo then redo works when the edit emptied the composer", () => {
  const emptied: UndoEntry = { before: "@a.ts", caret: 5, after: "" };
  const stacks = { undo: pushEntry([], emptied), redo: [] };
  const undone = historyStep(stacks, "", undoKey, "MacIntel");

  assert.equal(undone?.text, "@a.ts");
  assert.equal(historyStep(undone ?? stacks, "@a.ts", redoKey, "MacIntel")?.text, "");
});
