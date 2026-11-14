import assert from "node:assert/strict";
import { test } from "node:test";

import type {
  BackgroundTask,
  BackgroundTasksUpdate,
} from "../contract/background/background-tasks-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import {
  applyUpdate,
  backgroundLineLabel,
  backgroundOf,
  hasBackgroundTasks,
  leavesAwake,
  listsWakeup,
  runningOf,
  runningTasksLabel,
  unlistedCount,
  unlistedLine,
  WAKEUP_TASK_ID,
  wakesInLabel,
  withUpdate,
} from "./background-tasks-state.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";
const OTHER = "01920000-0000-7000-8000-00000000c002";

function task(id: string, description = id): BackgroundTask {
  return { id, kind: "command", description };
}

function chat(id: string, extra: Partial<ConversationSummary> = {}): ConversationSummary {
  return { conversation_id: id, status: "idle", ...extra } as ConversationSummary;
}

function update(tasks: BackgroundTask[], over: Partial<BackgroundTasksUpdate> = {}) {
  return { conversation_id: CHAT, awake: false, tasks, total: tasks.length, ...over };
}

test("the count wording is singular for one", () => {
  assert.equal(runningTasksLabel(1), "1 running task");
  assert.equal(runningTasksLabel(2), "2 running tasks");
  assert.equal(runningTasksLabel(23), "23 running tasks");
});

test("a summary without the fields reads as empty", () => {
  assert.equal(backgroundOf(chat(CHAT)).total, 0);
  assert.equal(hasBackgroundTasks(chat(CHAT)), false);
});

test("the full count wins over the listed tasks", () => {
  const read = backgroundOf(
    chat(CHAT, { background_tasks: [task("a")], background_task_count: 30 }),
  );

  assert.equal(read.total, 30);
  assert.equal(read.tasks.length, 1);
});

test("the unlisted rule counts tasks past the listed ones", () => {
  const listed = Array.from({ length: 20 }, (_, index) => task(`t${index}`));

  assert.equal(unlistedCount({ tasks: listed, total: 23 }), 3);
  assert.equal(unlistedCount({ tasks: listed, total: 20 }), 0);
  assert.equal(unlistedLine(3), "3 more not listed");
  assert.equal(unlistedLine(1), "1 more not listed");
});

test("the last live update wins over the summary and an earlier update", () => {
  const first = applyUpdate([chat(CHAT, { background_tasks: [task("old")] })], update([task("a")]));
  const second = applyUpdate(first, update([task("b"), task("c")]));

  assert.deepEqual(
    second[0]?.background_tasks?.map((each) => each.id),
    ["b", "c"],
  );
  assert.equal(second[0]?.background_task_count, 2);
});

test("an empty update clears both fields", () => {
  const cleared = applyUpdate([chat(CHAT, { background_tasks: [task("a")] })], update([]));

  assert.equal(hasBackgroundTasks(cleared[0]), false);
  assert.equal("background_tasks" in (cleared[0] ?? {}), false);
});

test("an update for another chat leaves the list as it was", () => {
  const chats = [chat(OTHER)];

  assert.equal(applyUpdate(chats, update([task("a")])), chats);
});

test("an awake update turns an idle chat to running", () => {
  const woken = applyUpdate([chat(CHAT)], update([task("a")], { awake: true }));

  assert.equal(woken[0]?.status, "running");
  assert.equal(leavesAwake(woken[0] as ConversationSummary, update([], { awake: false })), true);
  assert.equal(leavesAwake(chat(CHAT), update([], { awake: false })), false);
});

const WAKE = task(WAKEUP_TASK_ID, "Scheduled wake-up");
const MINUTES = 60_000;

test("a wake-up alone is not a running task and does not mark the chat working", () => {
  const waiting = chat(CHAT, { background_tasks: [WAKE], background_task_count: 1 });

  assert.equal(backgroundOf(waiting).total, 1);
  assert.equal(runningOf(backgroundOf(waiting)).total, 0);
  assert.equal(hasBackgroundTasks(waiting), false);
});

test("the wake-up leaves the running count and keeps the others", () => {
  const both = chat(CHAT, { background_tasks: [task("a"), WAKE], background_task_count: 2 });
  const running = runningOf(backgroundOf(both));

  assert.deepEqual(running.tasks, [task("a")]);
  assert.equal(running.total, 1);
});

test("the wake-up reads in minutes, then hours, then now", () => {
  const now = 1_000_000;

  assert.equal(wakesInLabel(now + 12 * MINUTES, now), "Wakes in 12 min");
  assert.equal(wakesInLabel(now + 10_000, now), "Wakes in 1 min");
  assert.equal(wakesInLabel(now + 60 * MINUTES, now), "Wakes in 1 h");
  assert.equal(wakesInLabel(now + 95 * MINUTES, now), "Wakes in 1 h 35 min");
  assert.equal(wakesInLabel(now - 1, now), "Waking now");
});

test("the line joins running tasks and the wake-up, and hides when both are empty", () => {
  assert.equal(backgroundLineLabel(2, "Wakes in 12 min"), "2 running tasks · Wakes in 12 min");
  assert.equal(backgroundLineLabel(0, "Wakes in 12 min"), "Wakes in 12 min");
  assert.equal(backgroundLineLabel(1, null), "1 running task");
  assert.equal(backgroundLineLabel(0, null), null);
});

test("an update that lists the wake-up keeps the chat's time and one that does not drops it", () => {
  const waiting = chat(CHAT, { wakeup_at: 5_000 });

  assert.equal(withUpdate(waiting, update([task("a"), WAKE])).wakeup_at, 5_000);
  assert.equal(withUpdate(waiting, update([task("a")])).wakeup_at, undefined);
  assert.equal("wakeup_at" in withUpdate(waiting, update([])), false);
  assert.equal(listsWakeup(update([WAKE])), true);
  assert.equal(listsWakeup(update([task("a")])), false);
});
