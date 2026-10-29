import assert from "node:assert/strict";
import { test } from "node:test";

import type { SetupStep } from "../../contract/worktree-edit-contract.ts";
import {
  setupFailed,
  setupRunning,
  setupSettled,
  setupSummary,
  stageRing,
} from "./worktree-setup-model.ts";

const steps = (...statuses: SetupStep["status"][]): SetupStep[] =>
  statuses.map((status, at) => ({
    stage: at === 0 ? "copy_files" : "script",
    status,
    detail: null,
  }));

test("a run is active while any stage runs or waits", () => {
  assert.equal(setupRunning(steps("succeeded", "running")), true);
  assert.equal(setupRunning(steps("pending", "pending")), true);
  assert.equal(setupRunning(steps("succeeded", "failed")), false);
});

test("failure and cancellation are not settled", () => {
  assert.equal(setupSettled(steps("succeeded", "skipped")), true);
  assert.equal(setupSettled(steps("succeeded", "cancelled")), false);
  assert.equal(setupFailed(steps("succeeded", "failed")), true);
});

test("the summary joins what the stages reported", () => {
  const done: SetupStep[] = [
    { stage: "copy_files", status: "succeeded", detail: "2 files copied" },
    { stage: "script", status: "succeeded", detail: "pnpm install" },
  ];

  assert.equal(setupSummary(done), "Worktree ready · 2 files copied, pnpm install");
  assert.equal(setupSummary(steps("succeeded")), "Worktree ready");
});

test("stages map to the shared status rings", () => {
  assert.equal(stageRing("running"), "working");
  assert.equal(stageRing("cancelled"), "stopped");
});
