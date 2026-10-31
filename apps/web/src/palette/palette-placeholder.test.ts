import assert from "node:assert/strict";
import { test } from "node:test";

import { PLACEHOLDER, placeholderFor } from "./palette-placeholder.ts";

test("the root field gets a short line on a phone only", () => {
  assert.equal(placeholderFor("root", true), "Search or > for actions");
  assert.equal(placeholderFor("root", false), PLACEHOLDER.root);
});

test("submenu lines are already short and stay the same on a phone", () => {
  assert.equal(placeholderFor("theme", true), PLACEHOLDER.theme);
  assert.equal(placeholderFor("new-chat-in", true), PLACEHOLDER["new-chat-in"]);
});
