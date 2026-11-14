import assert from "node:assert/strict";
import { test } from "node:test";

import type {
  BackgroundTask,
  BackgroundTasksUpdate,
} from "../contract/conversation/background-tasks-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import {
  applyUpdate,
  backgroundOf,
  hasBackgroundTasks,
  leavesAwake,
  runningTasksLabel,
  unlistedCount,
  unlistedLine,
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
