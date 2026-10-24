import assert from "node:assert/strict";
import { test } from "node:test";

import { chatId, commandId, deterministicUuid, runFolder, runId } from "./bench-ids.ts";

const KEY = { plan: "pilot", task: "t1", arm: "single-claude", repeat: 0, attempt: 0 };
const UUID_V7 = /^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;

test("the same inputs give the same UUIDv7-shaped id", () => {
  assert.equal(runId(KEY), runId({ ...KEY }));
  assert.match(runId(KEY), UUID_V7);
  assert.match(deterministicUuid([]), UUID_V7);
});

test("every key part changes the id", () => {
  const ids = new Set([
    runId(KEY),
    runId({ ...KEY, plan: "full" }),
    runId({ ...KEY, task: "t2" }),
    runId({ ...KEY, arm: "handoff" }),
    runId({ ...KEY, repeat: 1 }),
    runId({ ...KEY, attempt: 1 }),
  ]);

  assert.equal(ids.size, 6);
});

test("parts are not concatenated ambiguously", () => {
  assert.notEqual(deterministicUuid(["ab", "c"]), deterministicUuid(["a", "bc"]));
});

test("chat and command ids derive from the run and role", () => {
  const run = runId(KEY);

  assert.notEqual(chatId(run, "author"), chatId(run, "reviewer"));
  assert.equal(commandId(run, "author", 0, "send"), commandId(run, "author", 0, "send"));
  assert.notEqual(commandId(run, "author", 0, "send"), commandId(run, "author", 1, "send"));
  assert.notEqual(commandId(run, "author", 0, "send"), commandId(run, "author", 0, "interrupt"));
});

test("run folders are readable and stable", () => {
  assert.equal(runFolder(KEY), "t1--single-claude--r0--a0");
});
