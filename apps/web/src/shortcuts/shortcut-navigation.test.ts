import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings, type ActionId } from "./shortcut-actions.ts";
import { type Platform } from "./shortcut-combo.ts";
import { comboLabel } from "./shortcut-label.ts";
import { reservedKey } from "./shortcut-reserved.ts";

function labelOf(id: ActionId, platform: Platform): string | undefined {
  const combo = defaultBindings(platform).get(id);

  return combo ? comboLabel(combo, platform) : undefined;
}

test("the Mac navigation keys are the system ones", () => {
  assert.equal(labelOf("nav.back", "mac"), "⌘[");
  assert.equal(labelOf("nav.forward", "mac"), "⌘]");
  assert.equal(labelOf("sidebar.toggle", "mac"), "⌃⌘S");
});

test("off a Mac the sidebar key stays clear of save", () => {
  assert.notEqual(labelOf("sidebar.toggle", "other"), labelOf("composer.stash", "other"));
});

test("a browser tab takes back and forward first; the app does not", () => {
  for (const id of ["nav.back", "nav.forward"] as const) {
    const combo = defaultBindings("mac").get(id);

    assert.ok(combo);
    assert.equal(reservedKey(combo, { platform: "mac", desktopApp: false })?.kind, "browser");
    assert.equal(reservedKey(combo, { platform: "mac", desktopApp: true }), null);
  }
});
