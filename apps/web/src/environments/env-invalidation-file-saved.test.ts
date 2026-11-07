import assert from "node:assert/strict";
import { test } from "node:test";

import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { staleKeys } from "./env-invalidation.ts";

const SAVED: MarkhorEvent = {
  environment_id: "e",
  journal_generation: 1,
  seq: 1,
  conversation_id: "c1",
  run_id: null,
  command_id: null,
  at: "2026-10-26T09:00:00Z",
  type: "file.saved",
  data: { path: "src/main.rs", hash: "a".repeat(64), size: 13 },
};

function names(): string[] {
  return staleKeys("vps", SAVED).map((key) => key.join("/"));
}

test("a save re-reads every open file so other devices see it", () => {
  assert.ok(names().includes("env/vps/file"));
});

test("a save refreshes the git status and diffs the ship bar reads", () => {
  assert.ok(names().includes("env/vps/git-status"));
  assert.ok(names().includes("env/vps/diff"));
});

test("a save is not chat activity, so the chat list is left alone", () => {
  assert.ok(!names().includes("env/vps/conversations"));
});

test("a finished run re-reads cached files an agent may have changed", () => {
  const ended: MarkhorEvent = {
    ...SAVED,
    type: "run.ended",
    data: { status: "completed", error: null },
  };
  const keys = staleKeys("vps", ended).map((key) => key.join("/"));

  assert.ok(keys.includes("env/vps/file"));
});
