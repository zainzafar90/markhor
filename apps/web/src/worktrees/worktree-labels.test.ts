import assert from "node:assert/strict";
import { test } from "node:test";

import { keptBecause, worktreeCounts } from "./worktree-labels.ts";

test("removal refusals list every reason in plain words", () => {
  assert.equal(keptBecause(["not_merged"]), "Kept because its branch isn't merged yet.");
  assert.equal(
    keptBecause(["uncommitted_changes", "unpushed_commits", "run_active"]),
    "Kept because it has uncommitted changes, it has commits that aren't pushed and a run is going in its chat.",
  );
});

test("counts say unknown when git couldn't tell", () => {
  assert.equal(
    worktreeCounts({ uncommitted: 2, unpushed: 1 }),
    "2 uncommitted · 1 unpushed commit",
  );
  assert.equal(
    worktreeCounts({ uncommitted: null, unpushed: 0 }),
    "uncommitted unknown · 0 unpushed commits",
  );
});
