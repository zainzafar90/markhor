import assert from "node:assert/strict";
import { test } from "node:test";

import { startWatch, stepWatch } from "./voice-mode-run-watch.ts";

test("a run that began before the send is not the reply to wait for", () => {
  const first = stepWatch(startWatch("old"), "old");

  assert.equal(first.finished, null);
  assert.equal(first.watch.tracked, null);
});

test("the old run ending, with nothing new yet, finishes nothing", () => {
  assert.equal(stepWatch(startWatch("old"), null).finished, null);
});

test("the first new run is tracked and finishing it names its id", () => {
  const started = stepWatch(startWatch(null), "run-1");
  const running = stepWatch(started.watch, "run-1");
  const done = stepWatch(running.watch, null);

  assert.equal(started.watch.tracked, "run-1");
  assert.equal(running.finished, null);
  assert.equal(done.finished, "run-1");
});

test("a queued reply is the run after the one already going", () => {
  const during = stepWatch(startWatch("old"), "old");
  const gap = stepWatch(during.watch, null);
  const next = stepWatch(gap.watch, "mine");
  const done = stepWatch(next.watch, null);

  assert.equal(done.finished, "mine");
});

test("a tracked run replaced by another run counts as finished", () => {
  const started = stepWatch(startWatch(null), "run-1");

  assert.equal(stepWatch(started.watch, "run-2").finished, "run-1");
});
