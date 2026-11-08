import assert from "node:assert/strict";
import { test } from "node:test";

import { sessionLabel } from "./approval-session-label.ts";

test("Codex names what it remembers; others keep the plain label", () => {
  assert.equal(sessionLabel("codex", "command"), "Allow this command for session");
  assert.equal(sessionLabel("codex", "file_change"), "Allow these edits for session");
  assert.equal(sessionLabel("codex", "web"), "Allow for session");
  assert.equal(sessionLabel("claude", "command"), "Allow for session");
  assert.equal(sessionLabel(null, "file_change"), "Allow for session");
});

test("ACP agents scope their own always, so the button says always", () => {
  assert.equal(sessionLabel("acp", "command"), "Always allow");
});
