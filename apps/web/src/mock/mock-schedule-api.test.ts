import assert from "node:assert/strict";
import { test } from "node:test";

import { TASK, createBody, scheduleSetup, tasksOf } from "./mock-schedule-fixture.ts";

test("a created task shows in the list with a next run, so the view is not empty", async () => {
  const { api, chat } = scheduleSetup();
  const made = await api.createScheduleTask(createBody(chat));

  assert.ok(made.kind === "ok");
  assert.equal(made.status, 201);
  assert.equal(made.value.task.created_by, "person");

  const [task] = await tasksOf(api);

  assert.equal(task?.name, "Morning CI check");
  assert.notEqual(task?.next_due_at, null);
});

test("the same create sent again replays and makes no second task, so a retry is safe", async () => {
  const { api, chat } = scheduleSetup();

  await api.createScheduleTask(createBody(chat));

  const replay = await api.createScheduleTask(createBody(chat));

  assert.ok(replay.kind === "ok");
  assert.equal(replay.status, 200);
  assert.equal(replay.value.replayed, true);
  assert.equal((await tasksOf(api)).length, 1);
});

test("a task id reused for a different task is refused, not overwritten", async () => {
  const { api, chat } = scheduleSetup();

  await api.createScheduleTask(createBody(chat));

  const clash = await api.createScheduleTask(createBody(chat, { name: "Another" }));

  assert.ok(clash.kind === "rejected");
  assert.equal(clash.error.error, "command_id_conflict");
});

test("every 10 minutes is refused, since the floor is 15", async () => {
  const { api, chat } = scheduleSetup();
  const refused = await api.createScheduleTask(
    createBody(chat, { schedule: { kind: "every", minutes: 10 } }),
  );

  assert.ok(refused.kind === "rejected");
  assert.equal(refused.status, 400);
  assert.equal(refused.error.error, "invalid");
  assert.equal((await tasksOf(api)).length, 0);
});

test("a blank name or prompt is refused with the server's message", async () => {
  const { api, chat } = scheduleSetup();
  const noName = await api.createScheduleTask(createBody(chat, { name: "  " }));
  const noPrompt = await api.createScheduleTask(createBody(chat, { prompt: "" }));

  assert.ok(noName.kind === "rejected" && noPrompt.kind === "rejected");
  assert.match(noName.error.message, /name/);
  assert.match(noPrompt.error.message, /prompt/);
});

test("the 21st enabled task is refused instead of cut", async () => {
  const { api, chat } = scheduleSetup();

  for (let index = 0; index < 20; index += 1) {
    const id = `01920000-0000-7000-8000-0000000d${String(index).padStart(4, "0")}`;
    const made = await api.createScheduleTask(createBody(chat, { task_id: id }));

    assert.equal(made.kind, "ok");
  }

  const over = await api.createScheduleTask(createBody(chat, { task_id: TASK }));

  assert.ok(over.kind === "rejected");
  assert.match(over.error.message, /20/);
});

test("an edit with an old version is a settings_conflict and changes nothing", async () => {
  const { api, chat } = scheduleSetup();

  await api.createScheduleTask(createBody(chat));

  const stale = await api.updateScheduleTask(TASK, {
    expected_version: 7,
    name: "Renamed",
    prompt: "Check CI.",
    schedule: { kind: "every", minutes: 60 },
    time_zone: "UTC",
    target: { kind: "chat", conversation_id: chat },
    catch_up_minutes: 60,
    limit_guard_percent: 95,
  });

  assert.ok(stale.kind === "rejected");
  assert.equal(stale.error.error, "settings_conflict");
  assert.equal((await tasksOf(api))[0]?.name, "Morning CI check");
});

test("an edit at the current version saves and bumps the version", async () => {
  const { api, chat } = scheduleSetup();

  await api.createScheduleTask(createBody(chat));

  const saved = await api.updateScheduleTask(TASK, {
    expected_version: 1,
    name: "Renamed",
    prompt: "Check CI.",
    schedule: { kind: "every", minutes: 60 },
    time_zone: "UTC",
    target: { kind: "chat", conversation_id: chat },
    catch_up_minutes: 60,
    limit_guard_percent: 95,
  });

  assert.ok(saved.kind === "ok");
  assert.equal(saved.value.task.version, 2);
  assert.deepEqual(saved.value.task.schedule, { kind: "every", minutes: 60 });
});

test("pausing needs the current version and clears the next run", async () => {
  const { api, chat } = scheduleSetup();

  await api.createScheduleTask(createBody(chat));

  const stale = await api.setScheduleEnabled(TASK, { expected_version: 3, enabled: false });
  const paused = await api.setScheduleEnabled(TASK, { expected_version: 1, enabled: false });

  assert.ok(stale.kind === "rejected" && paused.kind === "ok");
  assert.equal(stale.error.error, "settings_conflict");
  assert.equal(paused.value.task.enabled, false);
  assert.equal(paused.value.task.next_due_at, null);
});
