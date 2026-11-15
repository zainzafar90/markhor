import assert from "node:assert/strict";
import { test } from "node:test";

import { isMenuKey } from "./deck-menu-key.ts";

test("ContextMenu and Shift+F10 open the menu", () => {
  assert.equal(isMenuKey({ key: "ContextMenu", shiftKey: false }), true);
  assert.equal(isMenuKey({ key: "F10", shiftKey: true }), true);
  assert.equal(isMenuKey({ key: "F10", shiftKey: false }), false);
  assert.equal(isMenuKey({ key: "Enter", shiftKey: true }), false);
});
