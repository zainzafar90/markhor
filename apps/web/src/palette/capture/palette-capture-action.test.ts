import assert from "node:assert/strict";
import { test } from "node:test";

import { captureActionItem } from "./palette-capture-action.ts";

test("capture needs an open chat", () => {
  assert.equal(captureActionItem(false).disabled, true);
  assert.equal(captureActionItem(true).disabled, false);
});
