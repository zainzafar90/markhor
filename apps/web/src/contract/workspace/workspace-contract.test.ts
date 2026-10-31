import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readArchiveConversation } from "../conversation/conversation-archive-contract.ts";
import { parseWith } from "../contract-reader.ts";
import { readEvent } from "../run/event-contract.ts";
import { readDiffReply } from "../git/git-contract.ts";
import { readRemoveWorktreeReply } from "../git/worktree-contract.ts";

const FIXTURE_DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function loadObject(file: string): Record<string, unknown> {
  const value: unknown = JSON.parse(readFileSync(new URL(file, FIXTURE_DIR), "utf8"));
  assert.ok(typeof value === "object" && value !== null && !Array.isArray(value));

  return { ...value };
}

test("workspace readers reject values outside the contract", () => {
  const kept = loadObject("reply-worktree-kept.json");
  const changed = loadObject("event-worktree-state-changed.json");
  const diff = loadObject("reply-diff.json");
  const files = diff["files"];
  assert.ok(Array.isArray(files));

  assert.equal(parseWith(readRemoveWorktreeReply, { ...kept, outcome: "maybe" }).ok, false);
  assert.equal(parseWith(readRemoveWorktreeReply, { ...kept, reasons: ["dirty"] }).ok, false);
  assert.equal(
    parseWith(readEvent, { ...changed, data: { worktree_id: kept["worktree_id"], state: "gone" } })
      .ok,
    false,
  );

  const image = { ...files[0], patch: { kind: "image" } };
  assert.equal(parseWith(readDiffReply, { ...diff, files: [image] }).ok, false);
});

test("project events have no conversation and archiving defaults to keeping", () => {
  const created = readEvent(loadObject("event-project-created.json"));

  assert.equal(created.conversation_id, null);
  assert.equal(created.type, "project.created");
  assert.deepEqual(readArchiveConversation({}), { remove_worktree: false });
});
