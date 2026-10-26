import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { matchesAction } from "../shortcuts/shortcut-match.ts";

const KEY = { key: "s", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };

const MAC = defaultBindings("mac");
const OTHER = defaultBindings("other");

test("Cmd+S on a Mac and Ctrl+S elsewhere save", () => {
  assert.equal(matchesAction({ ...KEY, metaKey: true }, "editor.save", MAC), true);
  assert.equal(matchesAction({ ...KEY, ctrlKey: true }, "editor.save", OTHER), true);
  assert.equal(matchesAction({ ...KEY, ctrlKey: true, key: "S" }, "editor.save", OTHER), true);
});

test("a bare s, Alt+S and Shift+Cmd+S do not", () => {
  assert.equal(matchesAction(KEY, "editor.save", MAC), false);
  assert.equal(matchesAction({ ...KEY, ctrlKey: true, altKey: true }, "editor.save", OTHER), false);
  assert.equal(matchesAction({ ...KEY, metaKey: true, shiftKey: true }, "editor.save", MAC), false);
});

test("Cmd+other keys do not", () => {
  assert.equal(matchesAction({ ...KEY, metaKey: true, key: "f" }, "editor.save", MAC), false);
});

test("a rebound save key saves and the old key no longer does", () => {
  const moved = rebound("mac", "editor.save", "Mod+Alt+S");

  assert.equal(matchesAction({ ...KEY, metaKey: true, altKey: true }, "editor.save", moved), true);
  assert.equal(matchesAction({ ...KEY, metaKey: true }, "editor.save", moved), false);
});

test("an unassigned save key saves nothing", () => {
  assert.equal(
    matchesAction({ ...KEY, metaKey: true }, "editor.save", rebound("mac", "editor.save", null)),
    false,
  );
});
