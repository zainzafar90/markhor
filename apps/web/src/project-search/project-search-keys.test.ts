import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { matchesAction } from "../shortcuts/shortcut-match.ts";
import { moveTarget, resultKey } from "./project-search-keys.ts";

const KEY = { key: "f", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };

const MAC = defaultBindings("mac");
const OTHER = defaultBindings("other");

test("Cmd+Shift+F on a Mac and Ctrl+Shift+F elsewhere open the search", () => {
  assert.equal(
    matchesAction({ ...KEY, key: "F", metaKey: true, shiftKey: true }, "search.project", MAC),
    true,
  );
  assert.equal(
    matchesAction({ ...KEY, key: "F", ctrlKey: true, shiftKey: true }, "search.project", OTHER),
    true,
  );
});

test("plain Cmd+F, a missing Shift, Alt or the other platform's modifier leave the key alone", () => {
  assert.equal(matchesAction({ ...KEY, metaKey: true }, "search.project", MAC), false);
  assert.equal(
    matchesAction({ ...KEY, ctrlKey: true, shiftKey: true }, "search.project", MAC),
    false,
  );
  assert.equal(
    matchesAction({ ...KEY, metaKey: true, shiftKey: true, altKey: true }, "search.project", MAC),
    false,
  );
  assert.equal(
    matchesAction({ ...KEY, key: "g", metaKey: true, shiftKey: true }, "search.project", MAC),
    false,
  );
});

test("a rebound project search key opens the search and the old key no longer does", () => {
  const moved = rebound("mac", "search.project", "Mod+Shift+G");

  assert.equal(
    matchesAction({ ...KEY, key: "G", metaKey: true, shiftKey: true }, "search.project", moved),
    true,
  );
  assert.equal(
    matchesAction({ ...KEY, key: "F", metaKey: true, shiftKey: true }, "search.project", moved),
    false,
  );
});

const ENTER = { key: "Enter", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };

test("Enter opens the viewer, Cmd+Enter the editor and Shift+Enter inserts", () => {
  assert.deepEqual(resultKey(ENTER, false, true), { kind: "open", how: "viewer" });
  assert.deepEqual(resultKey({ ...ENTER, metaKey: true }, false, true), {
    kind: "open",
    how: "editor",
  });
  assert.deepEqual(resultKey({ ...ENTER, ctrlKey: true }, false, false), {
    kind: "open",
    how: "editor",
  });
  assert.deepEqual(resultKey({ ...ENTER, shiftKey: true }, false, true), {
    kind: "open",
    how: "insert",
  });
});

test("Ctrl+Enter on a Mac is not the editor shortcut", () => {
  assert.deepEqual(resultKey({ ...ENTER, ctrlKey: true }, false, true), {
    kind: "open",
    how: "viewer",
  });
});

test("arrows and pages move the selection but Home and End stay in the text box", () => {
  for (const key of ["ArrowDown", "ArrowUp", "PageDown", "PageUp"]) {
    assert.deepEqual(resultKey({ ...ENTER, key }, false, true), { kind: "move", key });
  }

  assert.deepEqual(resultKey({ ...ENTER, key: "Home" }, false, true), { kind: "none" });
  assert.deepEqual(resultKey({ ...ENTER, key: "a" }, false, true), { kind: "none" });
});

test("an IME composing owns every key", () => {
  assert.deepEqual(resultKey(ENTER, true, true), { kind: "none" });
  assert.deepEqual(resultKey({ ...ENTER, key: "ArrowDown" }, true, true), { kind: "none" });
});

test("arrows wrap around the list and pages stop at its ends", () => {
  assert.equal(moveTarget("ArrowDown", 2, 3), 0);
  assert.equal(moveTarget("ArrowUp", 0, 3), 2);
  assert.equal(moveTarget("PageDown", 1, 30), 9);
  assert.equal(moveTarget("PageDown", 25, 30), 29);
  assert.equal(moveTarget("PageUp", 3, 30), 0);
  assert.equal(moveTarget("ArrowDown", 0, 0), -1);
});
