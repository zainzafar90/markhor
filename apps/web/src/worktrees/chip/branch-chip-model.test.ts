import assert from "node:assert/strict";
import { test } from "node:test";

import type { GitStatusReply } from "../../contract/git/git-status-contract.ts";
import { branchChipLabel, branchChipParts } from "./branch-chip-model.ts";

function status(patch: Partial<GitStatusReply>): GitStatusReply {
  return {
    environment_id: "e",
    conversation_id: "c",
    folder: "/p",
    branch: "feat/x",
    base_branch: "main",
    default_branch: "main",
    detached: false,
    no_commits: false,
    remote: "origin",
    upstream: null,
    ahead: 2,
    behind: 1,
    uncommitted: 3,
    unpushed: 2,
    files: [],
    files_truncated: false,
    pr: { number: 12, url: "u", state: "open", checks: null, head: null },
    pr_unavailable: null,
    fetch: "done",
    ...patch,
  };
}

test("every part of the chip shows in its spoken label", () => {
  const parts = branchChipParts(status({}), null);

  assert.ok(parts);
  assert.equal(
    branchChipLabel(parts),
    "Branch feat/x, 2 ahead, 1 behind, uncommitted changes, PR 12",
  );
});

test("a clean branch says only its name", () => {
  const parts = branchChipParts(status({ ahead: 0, behind: 0, uncommitted: 0, pr: null }), null);

  assert.ok(parts);
  assert.equal(branchChipLabel(parts), "Branch feat/x");
});

test("no branch anywhere means no chip", () => {
  assert.equal(branchChipParts(status({ branch: null }), null), null);
  assert.equal(branchChipParts(null, null), null);
});
