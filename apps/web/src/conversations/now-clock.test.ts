import assert from "node:assert/strict";
import { test } from "node:test";

import { createNowClock, type ClockEnvironment } from "./now-clock.ts";

type Fake = ClockEnvironment & {
  time: number;
  shown: boolean;
  timers: Set<() => void>;
  showing: Set<() => void>;
};

function fake(): Fake {
  const timers = new Set<() => void>();
  const showing = new Set<() => void>();
  const env: Fake = {
    time: 1_000,
    shown: true,
    timers,
    showing,
    now: () => env.time,
    every(run) {
      timers.add(run);

      return () => timers.delete(run);
    },
    visible: () => env.shown,
    onShown(run) {
      showing.add(run);

      return () => showing.delete(run);
    },
  };

  return env;
}

test("many listeners share one timer, which stops with the last one", () => {
  const env = fake();
  const clock = createNowClock(60_000, env);
  const offA = clock.subscribe(() => {});
  const offB = clock.subscribe(() => {});

  assert.equal(env.timers.size, 1);
  offA();
  assert.equal(env.timers.size, 1);
  offB();
  assert.equal(env.timers.size, 0);
  assert.equal(env.showing.size, 0);
});

test("a tick moves the time on and tells every listener", () => {
  const env = fake();
  const clock = createNowClock(60_000, env);
  let heard = 0;

  clock.subscribe(() => (heard += 1));
  env.time = 2_000;
  [...env.timers].forEach((run) => run());

  assert.equal(clock.get(), 2_000);
  assert.equal(heard, 1);
});

test("a hidden page does not tick, and catches up when shown", () => {
  const env = fake();
  const clock = createNowClock(60_000, env);

  clock.subscribe(() => {});
  env.shown = false;
  env.time = 9_000;
  [...env.timers].forEach((run) => run());

  assert.equal(clock.get(), 1_000);

  env.shown = true;
  [...env.showing].forEach((run) => run());

  assert.equal(clock.get(), 9_000);
});

test("the first listener after a quiet spell starts from the current time", () => {
  const env = fake();
  const clock = createNowClock(60_000, env);

  env.time = 5_000;
  clock.subscribe(() => {});

  assert.equal(clock.get(), 5_000);
});
