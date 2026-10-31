import assert from "node:assert/strict";
import { test } from "node:test";

import type { CleanupReport } from "../../contract/git/worktree-cleanup-contract.ts";
import { planCleanup } from "./worktree-cleanup-groups.ts";

const ID = "018f0000-0000-7000-8000-000000000001";

function row(branch: string, reason: "merged" | "idle", size: number | null) {
  return { worktree_id: ID, branch, path: `/w/${branch}`, reason, size_bytes: size };
}

function report(removed: CleanupReport["removed"]): CleanupReport {
  return { environment_id: ID, dry_run: true, removed, kept: [] };
}

test("rows group by reason, merged first", () => {
  const plan = planCleanup(
    report([row("a", "idle", 10), row("b", "merged", 20), row("c", "merged", 5)]),
  );

  assert.deepEqual(
    plan.groups.map((group) => [group.reason, group.rows.length]),
    [
      ["merged", 2],
      ["idle", 1],
    ],
  );
  assert.equal(plan.count, 3);
  assert.equal(plan.bytes, 35);
});

test("an unmeasured size makes the total unknown", () => {
  assert.equal(planCleanup(report([row("a", "merged", null), row("b", "idle", 4)])).bytes, null);
});

test("nothing to remove gives no groups", () => {
  const plan = planCleanup(report([]));

  assert.deepEqual(plan.groups, []);
  assert.equal(plan.count, 0);
  assert.equal(plan.bytes, 0);
});

test("confirmation IDs include only removable preview rows", () => {
  const preview = report([row("a", "merged", 10)]);

  preview.kept.push({ worktree_id: "kept", branch: "b", reasons: ["shared"] });

  assert.deepEqual(planCleanup(preview).ids, [ID]);
  assert.deepEqual(planCleanup(report([])).ids, []);
});
