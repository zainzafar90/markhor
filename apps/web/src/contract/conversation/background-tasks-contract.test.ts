import assert from "node:assert/strict";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readBackgroundTasksUpdate } from "./background-tasks-contract.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";

const update = {
  conversation_id: CHAT,
  awake: false,
  tasks: [{ id: "a", kind: "terminal", description: "pnpm dev" }],
  total: 1,
};

test("an unknown task kind reads as a command", () => {
  assert.equal(readBackgroundTasksUpdate(update).tasks[0]?.kind, "command");
});

test("a task without a description is refused", () => {
  const broken = { ...update, tasks: [{ id: "a", kind: "agent" }] };

  assert.equal(parseWith(readBackgroundTasksUpdate, broken).ok, false);
});

test("a negative total is refused", () => {
  assert.equal(parseWith(readBackgroundTasksUpdate, { ...update, total: -1 }).ok, false);
});
