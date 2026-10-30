import assert from "node:assert/strict";
import { test } from "node:test";

import { addRequest, folderProblem, freshFolderNotice, labelProblem } from "./accounts-form.ts";

test("an empty or blank label is refused before any request is made", () => {
  assert.equal(labelProblem(""), "Give the account a name.");
  assert.equal(labelProblem("   "), "Give the account a name.");
  assert.equal(labelProblem("Work"), null);
});

test("a label over the server's limit is refused with the limit named", () => {
  assert.equal(labelProblem("x".repeat(41)), "Use 40 characters or fewer.");
  assert.equal(labelProblem("x".repeat(40)), null);
});

test("an existing folder must be a full path, and none means Markhor makes one", () => {
  assert.equal(folderProblem(""), null);
  assert.equal(folderProblem("  "), null);
  assert.equal(folderProblem("/home/zain/claude-work"), null);
  assert.equal(folderProblem("work"), "Use a full path that starts with /.");
  assert.equal(folderProblem("~/claude"), "Use a full path that starts with /.");
});

test("the request trims the label and leaves the folder out when it is blank", () => {
  assert.deepEqual(addRequest({ harness: "claude", label: " Work ", folder: " " }), {
    harness: "claude",
    label: "Work",
  });
  assert.deepEqual(addRequest({ harness: "codex", label: "Home", folder: " /srv/codex " }), {
    harness: "codex",
    label: "Home",
    folder: "/srv/codex",
  });
});

test("a fresh Claude folder says what it lacks and that nothing is copied", () => {
  const notice = freshFolderNotice("claude");

  assert.match(notice ?? "", /settings, memory, agents, commands and MCP servers/);
  assert.match(notice ?? "", /Nothing is copied/);
  assert.equal(freshFolderNotice("codex") === null, false);
});
