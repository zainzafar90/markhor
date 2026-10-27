import assert from "node:assert/strict";
import { test } from "node:test";

import { createDemoMockApi } from "./mock-demo.ts";
import { TASK, createBody, later, scheduleSetup, tasksOf } from "./mock-schedule-fixture.ts";

test("run now adds a run that goes queued, then running, then done", async () => {
  const { api, chat } = scheduleSetup();

  await api.createScheduleTask(createBody(chat));

  const started = await api.runScheduleTaskNow(TASK, "op");

  assert.ok(started.kind === "ok");
  assert.equal(started.value.run.state, "queued");
  assert.equal(started.value.run.conversation_id, chat);

  await later(300);
  assert.equal((await tasksOf(api))[0]?.last_run?.state, "running");

  await later(200);
  assert.equal((await tasksOf(api))[0]?.last_run?.state, "done");
});

test("run now while a run is open is skipped as still running, not stacked", async () => {
  const { api, chat } = scheduleSetup();

  await api.createScheduleTask(createBody(chat));
  await api.runScheduleTaskNow(TASK, "op");

  const second = await api.runScheduleTaskNow(TASK, "op");

  assert.ok(second.kind === "ok");
  assert.equal(second.value.run.state, "skipped");
  assert.equal(second.value.run.reason, "still running");
});

test("run history lists newest first and a deleted task has none", async () => {
  const { api, chat } = scheduleSetup();

  await api.createScheduleTask(createBody(chat));
  await api.runScheduleTaskNow(TASK, "op");
  await later(500);
  await api.runScheduleTaskNow(TASK, "op");

  const runs = await api.listScheduleRuns(TASK, 20);

  assert.ok(runs.kind === "ok");
  assert.equal(runs.value.runs.length, 2);
  assert.equal(runs.value.runs[0]?.state, "queued");

  await api.deleteScheduleTask(TASK);

  const gone = await api.listScheduleRuns(TASK, 20);

  assert.ok(gone.kind === "rejected");
  assert.equal(gone.status, 404);
});

test("a chat that did not stop at a limit has no resume offer", async () => {
  const { api, chat } = scheduleSetup();
  const offer = await api.getResumeOffer(chat);

  assert.ok(offer.kind === "ok");
  assert.equal(offer.value.offer, null);
});

test("the demo has a limit chat whose offer can be taken once, and a stale run is refused", async () => {
  const api = createDemoMockApi({ perf: false, empty: false, projects: 2 });
  const limit = [...api.server.journal.conversations.values()].find(
    (chat) => chat.title === "Hit the usage limit",
  );

  assert.ok(limit);

  const offer = await api.getResumeOffer(limit.id);

  assert.ok(offer.kind === "ok" && offer.value.offer !== null);

  const stale = await api.resumeAtReset(limit.id, { task_id: TASK, run_id: TASK });
  const taken = await api.resumeAtReset(limit.id, {
    task_id: TASK,
    run_id: offer.value.offer.run_id,
  });
  const again = await api.resumeAtReset(limit.id, {
    task_id: TASK,
    run_id: offer.value.offer.run_id,
  });

  assert.ok(stale.kind === "rejected" && taken.kind === "ok" && again.kind === "ok");
  assert.equal(stale.error.error, "run_mismatch");
  assert.equal(taken.value.task.schedule.kind, "once");
  assert.equal(again.value.replayed, true);
});

test("the demo starts with tasks, one an agent made and left paused for the person", async () => {
  const api = createDemoMockApi({ perf: false, empty: false, projects: 2 });
  const tasks = await tasksOf(api);
  const agent = tasks.find((task) => task.created_by === "agent");

  assert.ok(tasks.length >= 3);
  assert.equal(agent?.enabled, false);
  assert.equal(agent?.paused_reason, "waiting for your OK");
});
