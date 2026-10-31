import assert from "node:assert/strict";
import { test } from "node:test";

import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { worktreeLookup } from "./workspace-worktrees.ts";

function worktree(id: string): WorktreeStatus {
  return {
    worktree_id: id,
    project_id: "p",
    kind: "folder",
    path: `/w/${id}`,
    branch: `feat/${id}`,
    base_branch: "main",
    base_commit: "abc",
    conversation_id: `c-${id}`,
    state: "active",
    pr_url: null,
    pr_number: null,
    created_at: "2026-10-25T12:00:00Z",
    uncommitted: null,
    unpushed: null,
    size_bytes: null,
  };
}

/* counts every row read, to catch a linear scan per lookup */
function counted(rows: WorktreeStatus[]): { rows: WorktreeStatus[]; reads(): number } {
  let reads = 0;
  const proxy = new Proxy(rows, {
    get(target, key, receiver) {
      if (typeof key === "string" && /^\d+$/.test(key)) {
        reads += 1;
      }

      return Reflect.get(target, key, receiver);
    },
  });

  return { rows: proxy, reads: () => reads };
}

test("finds worktrees per environment and misses cleanly", () => {
  const find = worktreeLookup(
    ["a", "b"],
    [{ environment_id: "a", worktrees: [worktree("w1")], untracked: [] }, undefined],
  );

  assert.equal(find("a", "w1")?.branch, "feat/w1");
  assert.equal(find("b", "w1"), null);
  assert.equal(find("c", "w1"), null);
});

test("ten thousand chat lookups read each worktree once, not once per chat", () => {
  const list = counted(Array.from({ length: 10_000 }, (_, at) => worktree(`w${at}`)));
  const find = worktreeLookup(
    ["a"],
    [{ environment_id: "a", worktrees: list.rows, untracked: [] }],
  );

  for (let at = 0; at < 10_000; at += 1) {
    assert.equal(find("a", `w${at}`)?.worktree_id, `w${at}`);
  }

  assert.ok(list.reads() <= 10_000, `read ${list.reads()} rows`);
});
