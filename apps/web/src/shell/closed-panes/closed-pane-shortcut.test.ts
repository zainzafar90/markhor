import assert from "node:assert/strict";
import { test } from "node:test";

import { actionById, defaultBindings } from "../../shortcuts/shortcut-actions.ts";

test("reopen closed panel has a default key on both platforms", () => {
  assert.ok(actionById("panel.reopen"));
  assert.ok(defaultBindings("mac").get("panel.reopen"));
  assert.ok(defaultBindings("other").get("panel.reopen"));
});
