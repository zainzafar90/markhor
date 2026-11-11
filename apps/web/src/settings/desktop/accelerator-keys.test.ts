import assert from "node:assert/strict";
import { test } from "node:test";

import { acceleratorKeys } from "./accelerator-keys.ts";

test("maps modifiers to Mac marks", () => {
  assert.deepEqual(acceleratorKeys("CmdOrCtrl+Shift+K"), ["⌘", "⇧", "K"]);
  assert.deepEqual(acceleratorKeys(""), []);
});
