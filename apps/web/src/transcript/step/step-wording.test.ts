import assert from "node:assert/strict";
import { test } from "node:test";

import { stepSentence, type StepCounts } from "./step-wording.ts";

const NONE: StepCounts = {
  command: 0,
  files: 0,
  blind: 0,
  editing: 0,
  read: 0,
  search: 0,
  fetch: 0,
  agents: 0,
  todo: 0,
  other: 0,
  thoughts: 0,
  failed: 0,
};

test("counts join with commas, in the Claude app's words", () => {
  assert.equal(
    stepSentence({ ...NONE, command: 2, read: 5, other: 1 }),
    "Ran 2 commands, read 5 files, used a tool",
  );
});

test("several unnamed tools read as a count", () => {
  assert.equal(stepSentence({ ...NONE, other: 3 }), "Used 3 tools");
});

test("a failure comes last", () => {
  assert.equal(stepSentence({ ...NONE, command: 1, failed: 1 }), "Ran 1 command, 1 failed");
});

test("thoughts show only when nothing else was done", () => {
  assert.equal(stepSentence({ ...NONE, thoughts: 1 }), "Thought process");
  assert.equal(stepSentence({ ...NONE, thoughts: 3, read: 1 }), "Read 1 file");
});

test("nothing counted is an empty sentence, never invented words", () => {
  assert.equal(stepSentence(NONE), "");
});
