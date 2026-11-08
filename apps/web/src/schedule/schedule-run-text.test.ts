import assert from "node:assert/strict";
import { test } from "node:test";

import type { ScheduleRunView } from "../contract/schedule/schedule-run-contract.ts";
import { cleanupOffer, runChip, targetText } from "./schedule-run-text.ts";

function run(patch: Partial<ScheduleRunView>): ScheduleRunView {
  return {
    run_id: "01920000-0000-7000-8000-00000000a001",
    task_id: "01920000-0000-7000-8000-00000000d001",
    due_at: "2026-10-27T09:00:00Z",
    state: "done",
    reason: null,
    conversation_id: null,
    command_id: null,
    ended_at: null,
    ...patch,
  };
}

test("a skipped run shows why it was skipped, so a gap is explained", () => {
  assert.deepEqual(runChip(run({ state: "skipped", reason: "still running" })), {
    label: "Skipped",
    reason: "still running",
    tone: "warn",
  });
});

test("a failed run keeps its reason and reads as a failure", () => {
  assert.deepEqual(runChip(run({ state: "failed", reason: "server restarted" })), {
    label: "Failed",
    reason: "server restarted",
    tone: "bad",
  });
});

test("a missed run is warned about, not shown as done", () => {
  assert.equal(runChip(run({ state: "missed" })).tone, "warn");
});

test("open states read as active and a finished run as good", () => {
  assert.equal(runChip(run({ state: "queued" })).tone, "active");
  assert.equal(runChip(run({ state: "running" })).tone, "active");
  assert.equal(runChip(run({ state: "pending" })).tone, "active");
  assert.equal(runChip(run({ state: "done" })).tone, "good");
});

const NAMES = {
  chatTitle: (id: string): string | null => (id === "c1" ? "Flaky queue test" : null),
  projectName: (id: string): string | null => (id === "p1" ? "markhor" : null),
};

test("a chat target shows the chat's title", () => {
  assert.equal(targetText({ kind: "chat", conversation_id: "c1" }, NAMES), "Flaky queue test");
});

test("a chat target the page cannot find says so instead of showing an id", () => {
  assert.equal(
    targetText({ kind: "chat", conversation_id: "c2" }, NAMES),
    "A chat that isn't loaded",
  );
});

test("a new-chat target names its project and the worktree mode", () => {
  const base = { kind: "new_chat", project_id: "p1", harness: null, model: null, effort: null };

  assert.equal(
    targetText({ ...base, kind: "new_chat", mode: "in_folder" }, NAMES),
    "New chat in markhor",
  );
  assert.equal(
    targetText({ ...base, kind: "new_chat", mode: "worktree" }, NAMES),
    "New chat in markhor (worktree)",
  );
});

test("a run skipped at the worktree limit offers cleanup for the task's project", () => {
  const target = {
    kind: "new_chat",
    project_id: "p1",
    mode: "worktree",
    harness: null,
    model: null,
    effort: null,
  } as const;
  const capped = run({ state: "skipped", reason: "worktree limit" });

  assert.deepEqual(cleanupOffer(capped, target), { projectId: "p1" });
  assert.equal(cleanupOffer(run({ state: "skipped", reason: "still running" }), target), null);
  assert.equal(cleanupOffer(run({ state: "done" }), target), null);
  assert.equal(cleanupOffer(capped, { kind: "chat", conversation_id: "c1" }), null);
});

test("a new-chat target in a project the page cannot find says so", () => {
  const target = {
    kind: "new_chat",
    project_id: "p9",
    mode: "in_folder",
    harness: null,
    model: null,
    effort: null,
  } as const;

  assert.equal(targetText(target, NAMES), "New chat in a project that isn't loaded");
});
