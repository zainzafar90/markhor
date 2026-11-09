import assert from "node:assert/strict";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readSchedule, readScheduleTarget } from "./schedule-plan-contract.ts";
import { readScheduleRun } from "./schedule-run-contract.ts";
import { readScheduleTaskReply } from "./schedule-task-contract.ts";
import { taskFixture } from "../../schedule/schedule-fixture.ts";

const NEW_CHAT = {
  kind: "new_chat",
  project_id: "01920000-0000-7000-8000-000000001001",
  mode: "in_folder",
  harness: null,
  model: null,
  effort: null,
};

test("a cron schedule is refused, since the server has no cron kind", () => {
  const cron = { kind: "cron", expr: "* * * * *" };

  assert.equal(parseWith((value) => readSchedule(value, "s"), cron).ok, false);
});

test("a weekday outside 0 to 6 is refused", () => {
  const week = { kind: "at_time", time: "09:00", weekdays: [7] };

  assert.equal(parseWith((value) => readSchedule(value, "s"), week).ok, false);
});

test("a target carrying a permission mode drops it, since runs never raise one", () => {
  const target = { ...NEW_CHAT, permission_mode: "full_access" };
  const parsed = parseWith((value) => readScheduleTarget(value, "t"), target);

  assert.equal(parsed.ok, true);
  assert.equal(parsed.ok && "permission_mode" in parsed.value, false);
});

test("a new-chat target in a mode the server does not know is refused", () => {
  const target = { ...NEW_CHAT, mode: "sandbox" };

  assert.equal(parseWith((value) => readScheduleTarget(value, "t"), target).ok, false);
});

test("a run state the page does not know is refused instead of shown as done", () => {
  const run = {
    run_id: "01920000-0000-7000-8000-00000000a001",
    task_id: "01920000-0000-7000-8000-00000000d001",
    due_at: "2026-10-27T09:00:00Z",
    state: "succeeded",
    reason: null,
    conversation_id: null,
    command_id: null,
    ended_at: null,
  };

  assert.equal(parseWith((value) => readScheduleRun(value, "r"), run).ok, false);
});

test("a task from an older server reads moved_on_seq as null", () => {
  const { moved_on_seq: _gone, ...old } = taskFixture();
  const body = {
    environment_id: "01920000-0000-7000-8000-000000001001",
    replayed: false,
    task: old,
  };
  const parsed = parseWith(readScheduleTaskReply, body);

  assert.equal(parsed.ok && parsed.value.task.moved_on_seq, null);
});
