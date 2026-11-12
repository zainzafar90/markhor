import assert from "node:assert/strict";
import { test } from "node:test";

import { compactActionItem } from "./palette-compact-action.ts";

const CONNECTING = "Not sent: still connecting. Try again in a moment.";

test("compact is gated while the chat cannot send", () => {
  const row = compactActionItem(true, CONNECTING);

  assert.equal(row.disabled, true);
  assert.equal(row.detail, CONNECTING);
});

test("compact runs once the chat can send", () => {
  const row = compactActionItem(true, null);

  assert.equal(row.disabled, false);
  assert.equal(row.detail, "");
});

test("compact asks for a chat before anything else", () => {
  assert.equal(compactActionItem(false, CONNECTING).detail, "Open a chat first");
});
