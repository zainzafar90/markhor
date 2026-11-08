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

test("a schedule change re-reads the task list and every task's runs", () => {
  assert.deepEqual(names(), ["env/vps/schedule"]);
});

test("a reconnect re-reads the schedule with everything else", () => {
  const keys = staleKeys("vps", null).map((key) => key.join("/"));

  assert.deepEqual(keys, ["env/vps"]);
});
