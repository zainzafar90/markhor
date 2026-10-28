import assert from "node:assert/strict";
import { test } from "node:test";

import { shellEscape, sheetFocusIndex, sidebarFocusTarget } from "./shell-focus.ts";

test("Escape closes shell overlays without dismissing one under a native dialog", () => {
  assert.equal(shellEscape({ key: "Escape", defaultPrevented: false }, false), true);
  assert.equal(shellEscape({ key: "Escape", defaultPrevented: false }, true), false);
  assert.equal(shellEscape({ key: "Escape", defaultPrevented: true }, false), false);
  assert.equal(shellEscape({ key: "Enter", defaultPrevented: false }, false), false);
});

test("sheet Tab traps wrap both directions and bring outside focus inside", () => {
  assert.equal(sheetFocusIndex(2, 3, false), 0);
  assert.equal(sheetFocusIndex(0, 3, true), 2);
  assert.equal(sheetFocusIndex(-1, 3, false), 0);
  assert.equal(sheetFocusIndex(-1, 3, true), 2);
  assert.equal(sheetFocusIndex(1, 3, false), null);
  assert.equal(sheetFocusIndex(-1, 0, false), null);
});

test("automatic sidebar collapse returns hidden-list focus to a visible control", () => {
  assert.equal(sidebarFocusTarget(true, false, false), "toggle");
  assert.equal(sidebarFocusTarget(true, false, true), "opener");
  assert.equal(sidebarFocusTarget(true, true, false), null);
  assert.equal(sidebarFocusTarget(false, false, false), null);
});
