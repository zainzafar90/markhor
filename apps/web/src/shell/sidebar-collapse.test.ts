import assert from "node:assert/strict";
import { test } from "node:test";

import { parseCollapsed } from "./sidebar-collapse.ts";

test("only a saved 1 collapses the sidebar", () => {
  assert.equal(parseCollapsed("1"), true);
  assert.equal(parseCollapsed("0"), false);
  assert.equal(parseCollapsed(null), false);
  assert.equal(parseCollapsed("true"), false);
});
