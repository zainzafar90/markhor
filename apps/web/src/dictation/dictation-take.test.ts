import assert from "node:assert/strict";
import { test } from "node:test";

import {
  clockVerdict,
  formatElapsed,
  MAX_TAKE_MS,
  releaseOutcome,
  sameSnapshot,
  secondsLeft,
  snapshotOf,
} from "./dictation-take.ts";

test("a key tapped under 300 ms with no speech cancels and teaches hold-to-talk", () => {
  const outcome = releaseOutcome({ source: "key", heldMs: 120, heard: false, listening: true });

  assert.equal(outcome, "cancel-hint");
});

test("a key held for a while stops the take on release", () => {
  const outcome = releaseOutcome({ source: "key", heldMs: 2400, heard: true, listening: true });

  assert.equal(outcome, "stop");
});

test("a quick key press that already heard speech still stops, not cancels", () => {
  const outcome = releaseOutcome({ source: "key", heldMs: 200, heard: true, listening: true });

  assert.equal(outcome, "stop");
});

test("a mic button tapped quickly keeps listening until the next tap", () => {
  const outcome = releaseOutcome({ source: "pointer", heldMs: 90, heard: false, listening: true });

  assert.equal(outcome, "keep");
});

test("a mic button held then released stops, like push to talk", () => {
  const outcome = releaseOutcome({ source: "pointer", heldMs: 1500, heard: true, listening: true });

  assert.equal(outcome, "stop");
});

test("a release before the mic is open cannot stop it, so the take keeps going", () => {
  const outcome = releaseOutcome({
    source: "pointer",
    heldMs: 1500,
    heard: false,
    listening: false,
  });

  assert.equal(outcome, "keep");
});

test("a take ends at two minutes and keeps what was said", () => {
  const verdict = clockVerdict({ elapsedMs: MAX_TAKE_MS, quietMs: 0, heard: true });

  assert.equal(verdict, "cap");
});

test("ten seconds of silence before any word cancels with no speech heard", () => {
  assert.equal(
    clockVerdict({ elapsedMs: 10_000, quietMs: 10_000, heard: false }),
    "silence-cancel",
  );
  assert.equal(clockVerdict({ elapsedMs: 9_900, quietMs: 9_900, heard: false }), "continue");
});

test("ten seconds of silence after speech ends the take and keeps the words", () => {
  assert.equal(clockVerdict({ elapsedMs: 40_000, quietMs: 10_000, heard: true }), "silence-stop");
});

test("elapsed time reads as minutes and padded seconds", () => {
  assert.equal(formatElapsed(0), "0:00");
  assert.equal(formatElapsed(7), "0:07");
  assert.equal(formatElapsed(75), "1:15");
  assert.equal(formatElapsed(120), "2:00");
});

test("the countdown shows only in the last 15 seconds", () => {
  assert.equal(secondsLeft(60_000), null);
  assert.equal(secondsLeft(MAX_TAKE_MS - 15_000), 15);
  assert.equal(secondsLeft(MAX_TAKE_MS - 14_100), 15);
  assert.equal(secondsLeft(MAX_TAKE_MS - 500), 1);
});

test("a snapshot changes only when something visible changed, so renders stay low", () => {
  const base = { elapsedMs: 3_010, level: 0.31, partial: "hello" };
  const first = snapshotOf(base);

  assert.ok(sameSnapshot(first, snapshotOf({ ...base, elapsedMs: 3_900 })));
  assert.ok(sameSnapshot(first, snapshotOf({ ...base, level: 0.29 })));
  assert.ok(!sameSnapshot(first, snapshotOf({ ...base, elapsedMs: 4_000 })));
  assert.ok(!sameSnapshot(first, snapshotOf({ ...base, partial: "hello there" })));
  assert.ok(!sameSnapshot(first, snapshotOf({ ...base, level: 0.9 })));
});
