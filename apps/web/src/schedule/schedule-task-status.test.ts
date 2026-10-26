import assert from "node:assert/strict";
import { test } from "node:test";

import { CHAT_ID, taskFixture } from "./schedule-fixture.ts";
import { chatClockLabel, nextRunForChat, taskStatus } from "./schedule-task-status.ts";

const CHAT_TARGET = { kind: "chat", conversation_id: CHAT_ID } as const;

test("an agent's task waiting for the person is marked as waiting, so nobody assumes it runs", () => {
  const task = taskFixture({
    enabled: false,
    created_by: "agent",
    paused_reason: "waiting for your OK",
    next_due_at: null,
  });

  assert.deepEqual(taskStatus(task), { kind: "agent_waiting" });
});

test("a task that paused itself keeps the server's reason", () => {
  const task = taskFixture({ enabled: false, paused_reason: "chat gone", next_due_at: null });

  assert.deepEqual(taskStatus(task), { kind: "paused", reason: "chat gone" });
});

test("a person's paused task without a reason is plain paused", () => {
  const task = taskFixture({ enabled: false, next_due_at: null });

  assert.deepEqual(taskStatus(task), { kind: "paused", reason: null });
});

test("an enabled task shows its next run in its own zone", () => {
  assert.deepEqual(taskStatus(taskFixture()), { kind: "scheduled", next: "Wed 28 Oct, 09:00" });
});

test("an enabled task with nothing due, like a finished one-off, says so", () => {
  assert.deepEqual(taskStatus(taskFixture({ next_due_at: null })), {
    kind: "scheduled",
    next: null,
  });
});

test("the chat clock picks the earliest enabled task aimed at that chat", () => {
  const late = taskFixture({
    task_id: "a",
    target: CHAT_TARGET,
    next_due_at: "2026-10-29T09:00:00Z",
  });
  const soon = taskFixture({
    task_id: "b",
    target: CHAT_TARGET,
    next_due_at: "2026-10-28T09:00:00Z",
  });

  assert.equal(nextRunForChat([late, soon], CHAT_ID)?.task_id, "b");
});

test("the chat clock ignores paused tasks, other chats, new-chat tasks and tasks with nothing due", () => {
  const paused = taskFixture({ target: CHAT_TARGET, enabled: false });
  const other = taskFixture({
    target: { kind: "chat", conversation_id: "01920000-0000-7000-8000-00000000c009" },
  });
  const fresh = taskFixture();
  const idle = taskFixture({ target: CHAT_TARGET, next_due_at: null });

  assert.equal(nextRunForChat([paused, other, fresh, idle], CHAT_ID), null);
});

test("the chat clock label names the task and when it runs", () => {
  const task = taskFixture({ target: CHAT_TARGET, name: "Nightly check" });

  assert.equal(chatClockLabel(task), "Next scheduled run: Wed 28 Oct, 09:00 (Nightly check)");
});
