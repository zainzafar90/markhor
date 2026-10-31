import assert from "node:assert/strict";
import { test } from "node:test";

import type { WorktreeSettings } from "../../contract/git/worktree-settings-contract.ts";
import {
  draftChange,
  draftOf,
  draftProblem,
  envListProblem,
  hasChange,
  parseEnvList,
  settingsChange,
  withChange,
} from "./worktree-settings-draft.ts";

const settings: WorktreeSettings = {
  environment_id: "e",
  worktree_branch_prefix: "markhor/",
  worktrees_root: null,
  previous_roots: [],
  cleanup_after_merge: true,
  idle_days: null,
};

test("a pending change shows in the draft and a revert is a change", () => {
  const pending = withChange(draftOf(settings), { worktree_branch_prefix: "wt/", idle_days: 0 });

  assert.equal(pending.prefix, "wt/");
  assert.equal(pending.idle, "");
  assert.deepEqual(draftChange(pending, draftOf(settings)), { worktree_branch_prefix: "markhor/" });
});

test("an untouched draft changes nothing", () => {
  assert.equal(hasChange(settingsChange(settings, draftOf(settings))), false);
});

test("only edited fields are sent", () => {
  const draft = { ...draftOf(settings), prefix: "wt/", afterMerge: false };

  assert.deepEqual(settingsChange(settings, draft), {
    worktree_branch_prefix: "wt/",
    cleanup_after_merge: false,
  });
});

test("clearing the idle days sends zero, clearing the folder sends empty", () => {
  const before = { ...settings, idle_days: 14, worktrees_root: "/w" };
  const draft = { ...draftOf(before), idle: "", root: "" };

  assert.deepEqual(settingsChange(before, draft), { worktrees_root: "", idle_days: 0 });
});

test("bad prefixes, folders and idle days are named", () => {
  const base = draftOf(settings);

  assert.match(draftProblem({ ...base, prefix: "a b/" }) ?? "", /Branch prefix/);
  assert.match(draftProblem({ ...base, root: "work/trees" }) ?? "", /absolute/);
  assert.match(draftProblem({ ...base, idle: "0" }) ?? "", /Idle days/);
  assert.match(draftProblem({ ...base, idle: "2.5" }) ?? "", /Idle days/);
  assert.equal(draftProblem({ ...base, root: "~/trees", idle: "30" }), null);
  assert.equal(draftProblem({ ...base, prefix: "" }), null);
});

test("the env list drops blanks and repeats and refuses outside paths", () => {
  assert.deepEqual(parseEnvList(" .env \n\n.env.local\n.env\n"), [".env", ".env.local"]);
  assert.match(envListProblem(["/etc/passwd"]) ?? "", /inside the project/);
  assert.match(envListProblem(["../x"]) ?? "", /inside the project/);
  assert.equal(envListProblem([".env", "apps/web/.env"]), null);
});
