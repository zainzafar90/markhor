import assert from "node:assert/strict";
import { test } from "node:test";

import { closesFind } from "./find-keys.ts";
import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { matchesAction } from "../shortcuts/shortcut-match.ts";

const MAC = defaultBindings("mac");
const OTHER = defaultBindings("other");

const KEY = { key: "f", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };

test("Cmd+F on a Mac and Ctrl+F elsewhere open find", () => {
  assert.equal(matchesAction({ ...KEY, metaKey: true }, "find.chat", MAC), true);
  assert.equal(matchesAction({ ...KEY, key: "F", ctrlKey: true }, "find.chat", OTHER), true);
});

test("the other platform's modifier, Shift or Alt leave the key alone", () => {
  assert.equal(matchesAction({ ...KEY, ctrlKey: true }, "find.chat", MAC), false);
  assert.equal(matchesAction({ ...KEY, metaKey: true }, "find.chat", OTHER), false);
  assert.equal(matchesAction({ ...KEY, metaKey: true, shiftKey: true }, "find.chat", MAC), false);
  assert.equal(matchesAction({ ...KEY, metaKey: true, altKey: true }, "find.chat", MAC), false);
  assert.equal(matchesAction({ ...KEY, key: "g", metaKey: true }, "find.chat", MAC), false);
});

test("a rebound find key opens find and the old key no longer does", () => {
  const moved = rebound("mac", "find.chat", "Mod+G");

  assert.equal(matchesAction({ ...KEY, key: "g", metaKey: true }, "find.chat", moved), true);
  assert.equal(matchesAction({ ...KEY, metaKey: true }, "find.chat", moved), false);
});

test("an unassigned find key opens nothing", () => {
  assert.equal(
    matchesAction({ ...KEY, metaKey: true }, "find.chat", rebound("mac", "find.chat", null)),
    false,
  );
});

test("escape closes find unless composing or already handled", () => {
  const esc = { key: "Escape", isComposing: false, keyCode: 27, defaultPrevented: false };

  assert.equal(closesFind(esc), true);
  assert.equal(closesFind({ ...esc, isComposing: true }), false);
  assert.equal(closesFind({ ...esc, keyCode: 229 }), false);
  assert.equal(closesFind({ ...esc, defaultPrevented: true }), false);
  assert.equal(closesFind({ ...esc, key: "Enter" }), false);
});
