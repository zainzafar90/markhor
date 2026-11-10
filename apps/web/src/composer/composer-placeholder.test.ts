import assert from "node:assert/strict";
import { test } from "node:test";

import { composerPlaceholder, newLineHint } from "./composer-placeholder.ts";

test("a waiting approval shows the decline hint over everything", () => {
  const state = { declining: true, running: true, agent: "Claude", newLine: null };

  assert.equal(composerPlaceholder(state), "Send to decline with feedback");
});

test("otherwise a running chat queues and an idle one messages the agent", () => {
  assert.equal(
    composerPlaceholder({ declining: false, running: true, agent: "Claude", newLine: null }),
    "Queue a follow-up…",
  );
  assert.equal(
    composerPlaceholder({ declining: false, running: false, agent: "Claude", newLine: null }),
    "Message Claude…",
  );
});

test("the new line hint follows the send key and platform", () => {
  assert.equal(newLineHint("enter", "mac"), "⇧↵ for a new line");
  assert.equal(newLineHint("enter", "other"), "Shift+Enter for a new line");
  assert.equal(newLineHint("mod-enter", "other"), "Enter for a new line");
});

test("the hint is appended to the idle placeholder but not the decline hint", () => {
  const newLine = "Shift+Enter for a new line";

  assert.equal(
    composerPlaceholder({ declining: false, running: false, agent: "Claude", newLine }),
    "Message Claude… Shift+Enter for a new line",
  );
  assert.equal(
    composerPlaceholder({ declining: true, running: false, agent: "Claude", newLine }),
    "Send to decline with feedback",
  );
});
