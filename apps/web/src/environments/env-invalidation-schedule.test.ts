import assert from "node:assert/strict";
import { test } from "node:test";

import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { staleKeys } from "./env-invalidation.ts";

const CHANGED: MarkhorEvent = {
  environment_id: "e",
  journal_generation: 1,
  seq: 1,
  conversation_id: null,
  run_id: null,
  command_id: null,
  at: "2026-10-26T09:00:00Z",
  type: "schedule.changed",
  data: {},
};

function names(): string[] {
  return staleKeys("vps", CHANGED).map((key) => key.join("/"));
}

test("a schedule change re-reads the task list, runs and resume offers", () => {
  assert.deepEqual(names(), ["env/vps/schedule", "env/vps/schedule-resume"]);
});

test("a chat mark re-reads that chat's resume offer", () => {
  const marked = {
    ...CHANGED,
    conversation_id: "c1",
    type: "conversation.marked",
    data: {},
  } as unknown as MarkhorEvent;
  const keys = staleKeys("vps", marked).map((key) => key.join("/"));

  assert.ok(keys.includes("env/vps/schedule-resume/c1"));
});

test("a reconnect re-reads the schedule with everything else", () => {
  const keys = staleKeys("vps", null).map((key) => key.join("/"));

  assert.deepEqual(keys, ["env/vps"]);
});
