import assert from "node:assert/strict";
import { test } from "node:test";

import type { SetupStep } from "../../contract/worktree-edit-contract.ts";
import {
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
