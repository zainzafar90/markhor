import assert from "node:assert/strict";
import { test } from "node:test";

import {
  approvalBodyText,
  approvalKind,
  approvalKindLabel,
  approvalRowText,
} from "./approval-kind.ts";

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

const JSON_READ = '{"file_path":"/tmp/markhor-live-shot.png"}';

test("a read approval shows the path in words", () => {
  assert.equal(approvalBodyText("file_read", "Read", JSON_READ), "Read /tmp/markhor-live-shot.png");
  assert.equal(approvalRowText("file_read", "Read", JSON_READ), "Read /tmp/markhor-live-shot.png");
});

test("the row shortens a deep path like a step row", () => {
  const deep = '{"file_path":"/a/b/c/d/e.ts"}';

  assert.equal(approvalRowText("file_read", "Read", deep), "Read …/c/d/e.ts");
  assert.equal(approvalBodyText("file_read", "Read", deep), "Read /a/b/c/d/e.ts");
});

test("other kinds and non-JSON stay as they are", () => {
  assert.equal(approvalBodyText("command", "Bash", "pnpm test"), "pnpm test");
  assert.equal(approvalRowText("other", "mcp__x", '{"a":1}'), '{"a":1}');
  assert.equal(approvalBodyText("file_read", "Read", "not json"), "not json");
  assert.equal(approvalRowText("file_read", "Read", "{}"), "{}");
});
