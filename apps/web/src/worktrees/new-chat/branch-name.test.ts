import assert from "node:assert/strict";
import { test } from "node:test";

import { branchProblem, sanitizeBranchName, typedBranch } from "./branch-name.ts";

test("spaces and banned characters become a valid ref", () => {
  assert.equal(sanitizeBranchName("markhor/Fix the login: now?"), "markhor/Fix-the-login-now");
  assert.equal(sanitizeBranchName("a..b//c"), "a.b/c");
  assert.equal(sanitizeBranchName("/.hidden/x.lock"), "hidden/x");
  assert.equal(sanitizeBranchName("  ...  "), "");
});

test("every sanitised name passes the ref check", () => {
  for (const raw of ["markhor/fix login", "-x", "a..b", "feat/@{1}", "tail.", "markhor/a.lock"]) {
    assert.equal(branchProblem(sanitizeBranchName(raw)), null, raw);
  }
});

test("invalid names say why", () => {
  assert.match(branchProblem("a b") ?? "", /spaces/);
  assert.match(branchProblem("x.lock") ?? "", /\.lock/);
  assert.match(branchProblem("/x") ?? "", /start/);
  assert.equal(branchProblem("markhor/ok-1"), null);
});

test("the bare prefix means the server names the branch", () => {
  assert.equal(typedBranch("markhor/", "markhor/"), null);
  assert.equal(typedBranch("", "markhor/"), null);
  assert.equal(typedBranch("markhor/login fix", "markhor/"), "markhor/login-fix");
});
