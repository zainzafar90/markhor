import assert from "node:assert/strict";
import { test } from "node:test";

import { headerActionsOverflow } from "./pane-header-width.ts";

test("secondary actions overflow using the chat header width, including 1120px with Details", () => {
  assert.equal(headerActionsOverflow(1120 - 300 - 320 - 24), true);
  assert.equal(headerActionsOverflow(760), false);
  assert.equal(headerActionsOverflow(759), true);
  assert.equal(headerActionsOverflow(1100), false);
});
