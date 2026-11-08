import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentLimits, LimitWindow } from "../contract/agent/usage-limits-contract.ts";
import { countedForSetup, runAtOnceText, setupRunsText, spendLines } from "./chat-group-spend.ts";

const NOW = Date.parse("2026-10-26T12:00:00Z");

function claude(windows: LimitWindow[]): AgentLimits {
  return {
    harness: "claude",
    source: "reported",
    latest: { harness: "claude", windows, plan: null, observed_at: "2026-10-26T11:59:00Z" },
  };
}

test("a target shows its percent and when the window resets", () => {
  const limits = claude([
    { id: "5h", label: "5 hours", used_fraction: 0.62, resets_at: "2026-10-26T14:20:00Z" },
  ]);

  assert.deepEqual(spendLines([{ harness: "claude" }], [limits], NOW, "UTC"), [
    "Claude Code 62% · resets 14:20",
  ]);
});

test("the fullest window speaks, since it is the one that stops the run first", () => {
  const limits = claude([
    { id: "5h", label: "5 hours", used_fraction: 0.2, resets_at: "2026-10-26T14:20:00Z" },
    { id: "7d", label: "7 days", used_fraction: 0.81, resets_at: "2026-10-30T09:00:00Z" },
  ]);

  assert.deepEqual(spendLines([{ harness: "claude" }], [limits], NOW, "UTC"), [
    "Claude Code 81% · resets 09:00",
  ]);
});

test("two targets on one agent share a line and say so, since they share one limit", () => {
  const limits = claude([
    { id: "5h", label: "5 hours", used_fraction: 0.62, resets_at: "2026-10-26T14:20:00Z" },
  ]);
  const lines = spendLines([{ harness: "claude" }, { harness: "claude" }], [limits], NOW, "UTC");

  assert.deepEqual(lines, ["Claude Code 62% · resets 14:20 (shared by 2)"]);
});

test("an agent with no reading says so instead of showing zero", () => {
  const none: AgentLimits = { harness: "codex", latest: null, source: "reported" };

  assert.deepEqual(spendLines([{ harness: "codex" }], [none], NOW, "UTC"), [
    "Codex: no limit reading yet",
  ]);
});

test("an agent missing from the reply is not guessed at", () => {
  assert.deepEqual(spendLines([{ harness: "pi" }], [], NOW, "UTC"), ["Pi: no limit reading yet"]);
});

test("a window that already reset is not shown as used", () => {
  const limits = claude([
    { id: "5h", label: "5 hours", used_fraction: 0.95, resets_at: "2026-10-26T11:00:00Z" },
  ]);

  assert.deepEqual(spendLines([{ harness: "claude" }], [limits], NOW, "UTC"), [
    "Claude Code: no limit reading yet",
  ]);
});

test("the run-at-once line counts every target", () => {
  assert.equal(runAtOnceText(4), "4 agents will run at once");
});

test("a worktree comparison counts setups only for new targets, excluding the open chat", () => {
  const scripts = [{ name: "setup", command: "pnpm install", timeout_secs: 300 }];

  assert.equal(setupRunsText(4, "worktree", scripts), "3 setup runs");
  assert.equal(setupRunsText(2, "worktree", scripts), "1 setup run");
  assert.equal(setupRunsText(1, "worktree", scripts), null);
});

test("shared-folder comparisons and projects without setup have no setup runs", () => {
  const scripts = [{ name: "test", command: "pnpm test", timeout_secs: 300 }];

  assert.equal(setupRunsText(4, "worktree", scripts), null);
  assert.equal(
    setupRunsText(4, "in_folder", [{ name: "setup", command: "pnpm install", timeout_secs: 300 }]),
    null,
  );
});

test("with the open chat out every target needs a setup run", () => {
  const scripts = [{ name: "setup", command: "pnpm install", timeout_secs: 300 }];

  assert.equal(setupRunsText(countedForSetup(3, "out"), "worktree", scripts), "3 setup runs");
  assert.equal(setupRunsText(countedForSetup(3, "in"), "worktree", scripts), "2 setup runs");
});
