import assert from "node:assert/strict";
import { test } from "node:test";

import type { SetupStep } from "../../contract/git/worktree-edit-contract.ts";
import {
  copyFailureLine,
  setupFailed,
  setupRunning,
  setupSettled,
  setupLine,
  setupNeedsStrip,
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

test("a copy failure keeps its line beside a script failure", () => {
  const both: SetupStep[] = [
    { stage: "copy_files", status: "failed", detail: "skipped two files" },
    { stage: "script", status: "failed", detail: null },
  ];

  assert.equal(copyFailureLine(both), "Setup failed · skipped two files");
  assert.equal(copyFailureLine(steps("succeeded", "failed")), null);
});

test("a succeeded setup leaves no strip; running and failed keep one line", () => {
  assert.equal(setupNeedsStrip(steps("succeeded", "skipped")), false);
  assert.equal(setupNeedsStrip(steps("succeeded", "running")), true);
  assert.equal(setupLine(steps("succeeded", "running")), "Setting up worktree");
  assert.equal(setupLine(steps("succeeded", "failed")), "Setup failed");
  assert.equal(setupLine(steps("succeeded", "cancelled")), "Setup stopped");
});

test("stages map to the shared status rings", () => {
  assert.equal(stageRing("running"), "working");
  assert.equal(stageRing("cancelled"), "stopped");
});
