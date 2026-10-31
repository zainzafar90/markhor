import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { gitProgressKey } from "../environments/env-query-keys.ts";
import { applyGitProgress, progressLabel, type ProgressNote } from "./git-progress.ts";

type ProgressEvent = Extract<MarkhorEvent, { type: "git.progress" }>;

function event(seq: number, state: "started" | "done"): ProgressEvent {
  return {
    environment_id: "e",
    journal_generation: 1,
    seq,
    conversation_id: "c",
    run_id: null,
    command_id: null,
    at: "2026-10-25T03:00:00Z",
    type: "git.progress",
    data: { action: "publish", phase: "push", state },
  };
}

test("a started phase reads as its verb and an ended one as nothing", () => {
  const note: ProgressNote = { progress: event(1, "started").data, seq: 1, atMs: 1_000 };

  assert.equal(progressLabel(note, 2_000), "Pushing…");
  assert.equal(progressLabel({ ...note, progress: event(2, "done").data }, 2_000), null);
  assert.equal(progressLabel(null, 2_000), null);
});

test("a started phase older than three minutes is a dead server, not a push", () => {
  const note: ProgressNote = { progress: event(1, "started").data, seq: 1, atMs: 0 };

  assert.equal(progressLabel(note, 3 * 60_000 + 1), null);
});

test("an older event never overwrites a newer one", () => {
  const client = new QueryClient();
  const key = gitProgressKey("env", "c");

  applyGitProgress(client, "env", event(5, "done"));
  applyGitProgress(client, "env", event(3, "started"));

  assert.equal(client.getQueryData<ProgressNote>(key)?.progress.state, "done");
});

test("the first event lands on the null the hook seeds", () => {
  const client = new QueryClient();
  const key = gitProgressKey("env", "c");

  client.setQueryData<ProgressNote | null>(key, null);
  applyGitProgress(client, "env", event(1, "started"));

  assert.equal(client.getQueryData<ProgressNote>(key)?.seq, 1);
});
