import assert from "node:assert/strict";
import { test } from "node:test";

import { baseScope, baseView, syncPick, type BaseInputs } from "./chat-group-base-model.ts";

const READY: BaseInputs = {
  picked: null,
  source: "markhor/abc",
  initial: "main",
  loading: false,
  failure: null,
};

test("scope exists only for an open worktree compare in a project", () => {
  assert.equal(baseScope("p1", true), "p1:worktree");
  assert.equal(baseScope("p1", false), null);
  assert.equal(baseScope(null, true), null);
});

test("a pick survives the same scope and clears on any change", () => {
  const pick = { scope: "p1:worktree", value: "develop" };

  assert.equal(syncPick(pick, "p1:worktree"), pick);
  assert.deepEqual(syncPick(pick, "p2:worktree"), { scope: "p2:worktree", value: null });
  assert.deepEqual(syncPick(pick, null), { scope: null, value: null });
});

test("the source branch is the default; a pick wins", () => {
  assert.equal(baseView(READY).value, "markhor/abc");
  assert.equal(baseView({ ...READY, picked: "develop" }).value, "develop");
  assert.equal(baseView({ ...READY, source: null }).value, "main");
});

test("loading blocks send", () => {
  assert.equal(baseView({ ...READY, loading: true }).blocked, "Reading branches…");
});

test("a failure falls back to the source branch, else blocks", () => {
  const failed = baseView({ ...READY, failure: "offline" });

  assert.equal(failed.blocked, null);
  assert.match(failed.notice ?? "", /new agents start from markhor\/abc/);

  const stuck = baseView({ ...READY, source: null, initial: null, failure: "offline" });

  assert.match(stuck.blocked ?? "", /Couldn't load branches/);
});
