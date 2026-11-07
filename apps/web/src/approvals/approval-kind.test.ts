import assert from "node:assert/strict";
import { test } from "node:test";

import { approvalKind, approvalKindLabel } from "./approval-kind.ts";

test("tool names map to what the agent wants to do", () => {
  assert.equal(approvalKind("Bash"), "command");
  assert.equal(approvalKind("commandExecution"), "command");

  for (const name of ["Edit", "Write", "apply_patch"]) {
    assert.equal(approvalKind(name), "file_change", name);
  }

  assert.equal(approvalKind("Read"), "file_read");
  assert.equal(approvalKind("WebFetch"), "web");
  assert.equal(approvalKind("WebSearch"), "web");
  assert.equal(approvalKind("ExitPlanMode"), "plan");
  assert.equal(approvalKind("mcp__linear__save_issue"), "other");
});

test("an unclassified tool keeps its own name as the label", () => {
  assert.equal(approvalKindLabel("command", "Bash"), "Command");
  assert.equal(approvalKindLabel("file_change", "Edit"), "File change");
  assert.equal(approvalKindLabel("other", "mcp__x"), "mcp__x");
});
