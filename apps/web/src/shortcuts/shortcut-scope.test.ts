import assert from "node:assert/strict";
import { test } from "node:test";

import { actionInScope } from "./shortcut-scope.ts";

function inside(region: string) {
  return { closest: (selector: string) => (selector.includes(region) ? {} : null) };
}

test("Save file cannot fire from the composer when both use Mod S", () => {
  assert.equal(actionInScope("editor.save", inside(".composer")), false);
  assert.equal(actionInScope("composer.stash", inside(".composer")), true);
});

test("Stash cannot fire from the editor, terminal or palette", () => {
  for (const region of [".fe-surface", ".terminal-surface", ".palette"]) {
    assert.equal(actionInScope("composer.stash", inside(region)), false);
  }

  assert.equal(actionInScope("editor.save", inside(".fe-surface")), true);
});

test("global actions still work outside a text surface", () => {
  assert.equal(actionInScope("panel.details", null), true);
  assert.equal(actionInScope("editor.save", null), false);
});
