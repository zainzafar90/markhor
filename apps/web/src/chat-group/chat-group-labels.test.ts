import assert from "node:assert/strict";
import { test } from "node:test";

import { targetLabels } from "./chat-group-labels.ts";

test("a label is the agent name plus the model when one is set", () => {
  const labels = targetLabels([
    { harness: "claude", model: "opus" },
    { harness: "codex", model: null },
  ]);

  assert.deepEqual(labels, ["Claude Code opus", "Codex"]);
});

test("two targets with one label become #1 and #2, so they can be told apart", () => {
  const labels = targetLabels([
    { harness: "claude", model: null },
    { harness: "claude", model: null },
    { harness: "codex", model: null },
  ]);

  assert.deepEqual(labels, ["Claude Code #1", "Claude Code #2", "Codex"]);
});

test("the same model on one agent is numbered, but a different model is not", () => {
  const labels = targetLabels([
    { harness: "claude", model: "opus" },
    { harness: "claude", model: "sonnet" },
    { harness: "claude", model: "opus" },
  ]);

  assert.deepEqual(labels, ["Claude Code opus #1", "Claude Code sonnet", "Claude Code opus #2"]);
});
