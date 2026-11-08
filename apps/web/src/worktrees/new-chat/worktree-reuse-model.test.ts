import assert from "node:assert/strict";
import { test } from "node:test";

import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";
import { reuseRows, reuseUnavailable } from "./worktree-reuse-model.ts";

const free = {
  worktree_id: "w-free",
  branch: "markhor/old",
  base_branch: "main",
  path: "/p/old",
  title: "Old spike",
};

function active(id: string, chat: string): WorktreeStatus {
  return {
    worktree_id: id,
    project_id: "p",
    kind: "folder",
    path: `/p/${id}`,
    branch: `markhor/${id}`,
    base_branch: "main",
    base_commit: "c",
    conversation_id: chat,
    state: "active",
    pr_url: null,
    pr_number: null,
    created_at: "2026-10-01T00:00:00Z",
    uncommitted: 0,
    unpushed: 0,
    size_bytes: null,
  };
}

test("free worktrees come first and can be picked", () => {
  const rows = reuseRows([free], [active("w-busy", "c1")], new Map([["c1", "Fix login"]]));

  assert.deepEqual(
    rows.map((row) => [row.id, row.busy]),
    [
      ["w-free", null],
      ["w-busy", "In use by “Fix login”"],
    ],
  );
});

test("a worktree the server offers is never also listed busy", () => {
  const rows = reuseRows([free], [active("w-free", "c1")], new Map());

  assert.equal(rows.length, 1);
  assert.equal(rows[0]?.busy, null);
});

test("busy rows without a known chat title still say why", () => {
  const rows = reuseRows([], [active("w1", "c9")], new Map());

  assert.equal(rows[0]?.busy, "In use by an open chat");
});

test("a failed reuse or worktree load is reported, not shown as empty", () => {
  assert.equal(reuseUnavailable([{ isError: false }, { isError: true }]), true);
  assert.equal(reuseUnavailable([{ isError: false }, { isError: false }]), false);
});
