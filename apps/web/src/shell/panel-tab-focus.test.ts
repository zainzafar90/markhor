import assert from "node:assert/strict";
import { test } from "node:test";

import { createFocusRequest, requestFocus, takeFocus } from "./panel-tab-focus.ts";

test("focus is taken once, by a visible strip on the requested pane", () => {
  const request = createFocusRequest();

  requestFocus(request, "diff");

  assert.equal(takeFocus(request, "terminal", true), false);
  assert.equal(takeFocus(request, "diff", false), false);
  assert.equal(takeFocus(request, "diff", true), true);
  assert.equal(takeFocus(request, "diff", true), false);
});
