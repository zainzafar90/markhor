import assert from "node:assert/strict";
import { test } from "node:test";

import {
  createThoughtTracker,
  statusSeconds,
  THINK_IDLE_MS,
  thinkingLine,
} from "./status-thought.ts";

const thought = (length: number) => ({ id: "t", kind: "reasoning", length });
const text = { id: "x", kind: "assistant_text", length: 0 };

test("no block or a non-thought block shows the word", () => {
  const tracker = createThoughtTracker();

  tracker.observe(null, 0);
  assert.equal(tracker.form(0), "word");
  tracker.observe(text, 10);
  assert.equal(tracker.form(10), "word");
});

test("a growing thought reads thinking, then thought once idle", () => {
  const tracker = createThoughtTracker();

  tracker.observe(thought(5), 1_000);
  tracker.observe(thought(50), 4_000);
  assert.equal(tracker.form(4_500), "thinking");
  assert.equal(tracker.form(4_000 + THINK_IDLE_MS), "thought");
  assert.equal(tracker.thoughtMs(), 3_000);
});

test("the next output returns to the word", () => {
  const tracker = createThoughtTracker();

  tracker.observe(thought(5), 0);
  tracker.observe(text, 6_000);
  assert.equal(tracker.form(6_000), "word");
});

test("thinking forms follow idle time, as on the phone", () => {
  assert.equal(thinkingLine(7, 3, 0), "7s · thinking…");
  assert.equal(thinkingLine(7, 3, 1_499), "7s · thinking…");
  assert.equal(thinkingLine(10, 4, 1_500), "10s · thought for 4s");
  assert.equal(thinkingLine(10, 0, 5_000), "10s · thought for 1s");
});

test("seconds text for each form", () => {
  assert.equal(statusSeconds("word", 7_000, 0), null);
  assert.equal(statusSeconds("thinking", 7_400, 0), "7s · thinking…");
  assert.equal(statusSeconds("thought", 10_000, 4_000), "10s · thought for 4s");
  assert.equal(statusSeconds("thought", 70_000, 0), "70s · thought for 1s");
});
