import assert from "node:assert/strict";
import { test } from "node:test";

import type { EventBody, MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createRunClock, formatElapsed, runTiming } from "./transcript-run-clock.ts";

function event(runId: string | null, at: string, body: EventBody): MarkhorEvent {
  return {
    environment_id: "env",
    journal_generation: 1,
    seq: 1,
    conversation_id: "c",
    run_id: runId,
    command_id: null,
    at,
    ...body,
  };
}

const started: EventBody = {
  type: "run.started",
  data: { native_session_id: "n", model: "sonnet" },
};
const ended: EventBody = { type: "run.ended", data: { status: "completed", error: null } };

test("formats elapsed time as seconds, minutes or hours", () => {
  assert.equal(formatElapsed(0), "0s");
  assert.equal(formatElapsed(999), "0s");
  assert.equal(formatElapsed(12_400), "12s");
  assert.equal(formatElapsed(252_000), "4m 12s");
  assert.equal(formatElapsed(3_780_000), "1h 3m");
});

test("formats bad or negative spans as zero", () => {
  assert.equal(formatElapsed(-5_000), "0s");
  assert.equal(formatElapsed(Number.NaN), "0s");
});

test("records start, end and model from run events", () => {
  const clock = createRunClock();

  clock.track(event("r1", "2026-10-24T10:00:00.000Z", started));
  assert.deepEqual(clock.timing("r1"), {
    startedAt: Date.parse("2026-10-24T10:00:00.000Z"),
    endedAt: null,
  });
  assert.equal(clock.model(), "sonnet");

  clock.track(event("r1", "2026-10-24T10:04:12.000Z", ended));

  const timing = clock.timing("r1");

  assert.equal(timing && timing.endedAt !== null && timing.endedAt - timing.startedAt, 252_000);
});

test("knows nothing about runs it did not see start", () => {
  const clock = createRunClock();

  clock.track(event("r2", "2026-10-24T10:04:12.000Z", ended));
  clock.track(event(null, "2026-10-24T10:00:00.000Z", started));
  clock.track(event("r3", "not a time", started));

  assert.equal(clock.timing("r2"), null);
  assert.equal(clock.timing("r3"), null);
  assert.equal(clock.model(), null);
});

test("a start time from the snapshot gives elapsed after a reload", () => {
  const clock = createRunClock();

  clock.seed({ run_id: "r4", started_at: "2026-10-24T10:00:00.000Z" });
  assert.deepEqual(clock.timing("r4"), {
    startedAt: Date.parse("2026-10-24T10:00:00.000Z"),
    endedAt: null,
  });
});

test("a seed never replaces a time already seen live", () => {
  const clock = createRunClock();

  clock.track(event("r5", "2026-10-24T10:00:00.000Z", started));
  clock.seed({ run_id: "r5", started_at: "2026-10-24T11:00:00.000Z" });
  assert.equal(clock.timing("r5")?.startedAt, Date.parse("2026-10-24T10:00:00.000Z"));
});

test("a seed with an unreadable time is ignored", () => {
  const clock = createRunClock();

  clock.seed({ run_id: "r6", started_at: "soon" });
  assert.equal(clock.timing("r6"), null);
});

const STORED = {
  kind: "run_status",
  status: "completed",
  error: null,
  started_at: "2026-10-24T03:00:00Z",
  ended_at: "2026-10-24T03:01:05Z",
} as const;

test("a reloaded run takes its time from the stored block", () => {
  assert.deepEqual(runTiming(createRunClock(), "run-1", STORED), {
    startedAt: Date.parse("2026-10-24T03:00:00Z"),
    endedAt: Date.parse("2026-10-24T03:01:05Z"),
  });
});

test("the live clock wins over the stored block", () => {
  const clock = createRunClock();

  clock.seed({ run_id: "run-1", started_at: "2026-10-24T02:00:00Z" });

  assert.equal(runTiming(clock, "run-1", STORED)?.startedAt, Date.parse("2026-10-24T02:00:00Z"));
});

test("a block with no stored times gives no timing", () => {
  const bare = { kind: "run_status", status: "completed", error: null, started_at: undefined };

  assert.equal(runTiming(createRunClock(), "run-1", bare), null);
  assert.equal(runTiming(createRunClock(), "run-1", undefined), null);
});

test("reacts once to a live run end, never to replay", () => {
  const clock = createRunClock();

  clock.track(event("r1", "2026-01-01T00:00:00Z", started));
  assert.equal(clock.reaction("r1"), null);
  clock.track(event("r1", "2026-01-01T00:00:05Z", ended));
  assert.equal(clock.reaction("r1"), "done");
  clock.reacted("r1");
  assert.equal(clock.reaction("r1"), null);
  assert.equal(clock.reaction("old"), null);
});
