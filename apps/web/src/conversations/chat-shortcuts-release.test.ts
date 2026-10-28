import assert from "node:assert/strict";
import { test } from "node:test";

import { parseCombo } from "../shortcuts/shortcut-combo.ts";
import { releasesCycle } from "./chat-shortcuts.ts";

test("releasing Shift keeps a backward recent-chat cycle open while Control is held", () => {
  const parsed = parseCombo("Ctrl+Shift+Tab", "mac");

  assert.ok(parsed.ok);
  assert.equal(releasesCycle("Shift", parsed.combo), false);
  assert.equal(releasesCycle("Control", parsed.combo), true);
});

test("a standalone function key commits its recent-chat cycle on its own release", () => {
  const parsed = parseCombo("F13", "mac");

  assert.ok(parsed.ok);
  assert.equal(releasesCycle("F13", parsed.combo), true);
  assert.equal(releasesCycle("Shift", parsed.combo), false);
});
