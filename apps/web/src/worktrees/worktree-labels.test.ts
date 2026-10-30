import assert from "node:assert/strict";
import { test } from "node:test";

import { aheadBehind, keptBecause, lossSummary, worktreeCounts } from "./worktree-labels.ts";

test("force removal names what is lost and what survives", () => {
  assert.equal(
    lossSummary({ branch: "markhor/spike", uncommitted: 3, unpushed: 1 }),
    "3 uncommitted files will be deleted for good. 1 unpushed commit stays recoverable from refs/markhor/recovered/markhor/spike.",
  );
});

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

test("ahead and behind read as arrows, or say why not", () => {
  assert.equal(aheadBehind(2, 1), "↑2 ↓1");
  assert.equal(aheadBehind(0, 0), "up to date");
  assert.equal(aheadBehind(null, 0), "no upstream");
});
