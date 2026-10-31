import assert from "node:assert/strict";
import { test } from "node:test";

import {
  AWAY_AFTER_MS,
  agoLabel,
  awayLabel,
  awaySince,
  comeBack,
  hide,
  sinceLabel,
  startClock,
} from "./away-clock.ts";

const T0 = Date.UTC(2026, 9, 29, 12, 0, 0);

test("input after under 30 minutes is not away", () => {
  const back = comeBack(startClock(T0), T0 + AWAY_AFTER_MS - 1);

  assert.equal(back.since, null);
  assert.equal(back.clock.lastInputAt, T0 + AWAY_AFTER_MS - 1);
});

test("input after 30 minutes with no input records the last input as the start", () => {
  const back = comeBack(startClock(T0), T0 + AWAY_AFTER_MS);

  assert.equal(back.since, T0);
});

test("hidden for 30 minutes counts even with recent input", () => {
  const clock = { ...startClock(T0), lastInputAt: T0 + 20 * 60_000, hiddenAt: T0 };
  const back = comeBack(clock, T0 + AWAY_AFTER_MS + 5 * 60_000);

  assert.equal(back.since, T0);
});

test("hidden for under 30 minutes is not away", () => {
  const hidden = hide(startClock(T0), T0);

  assert.equal(awaySince(hidden, T0 + AWAY_AFTER_MS - 1), null);
});

test("the earlier qualifying start wins", () => {
  const hidden = hide(startClock(T0), T0 + 10 * 60_000);

  assert.equal(awaySince(hidden, T0 + 3 * AWAY_AFTER_MS), T0);
});

test("hiding twice keeps the first hide", () => {
  const first = hide(startClock(T0), T0 + 1000);

  assert.equal(hide(first, T0 + 9000).hiddenAt, T0 + 1000);
});

test("coming back resets both timers so one break shows once", () => {
  const back = comeBack(hide(startClock(T0), T0), T0 + 2 * AWAY_AFTER_MS);

  assert.equal(back.clock.hiddenAt, null);
  assert.equal(comeBack(back.clock, back.clock.lastInputAt + 1000).since, null);
});

test("the break interval survives further input while refreshed rows arrive", () => {
  const until = T0 + AWAY_AFTER_MS;
  const back = comeBack(startClock(T0), until);

  assert.deepEqual(back.clock.interval, { since: T0, until });
  assert.deepEqual(comeBack(back.clock, until + 1000).clock.interval, { since: T0, until });
});

test("labels", () => {
  assert.equal(awayLabel(T0, T0 + 134 * 60_000), "2h 14m");
  assert.equal(awayLabel(T0, T0 + 45 * 60_000), "45m");
  assert.equal(awayLabel(T0, T0 + 120 * 60_000), "2h 00m");
  assert.equal(agoLabel(T0, T0 + 112 * 60_000), "1h 52m ago");
  assert.equal(agoLabel(T0, T0 + 5_000), "just now");
  assert.match(sinceLabel(T0), /^\d\d:\d\d$/);
});
