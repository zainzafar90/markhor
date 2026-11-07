import assert from "node:assert/strict";
import { test } from "node:test";

import { createToolStartClock, runningText } from "./tool-elapsed.ts";
import { createTicker, type TickerEnv } from "./tool-elapsed-ticker.ts";

test("running text counts seconds then minutes", () => {
  assert.equal(runningText(1_000, 1_000), "0s");
  assert.equal(runningText(0, 12_400), "12s");
  assert.equal(runningText(0, 63_000), "1m 3s");
});

test("a clock that ran backwards shows zero", () => {
  assert.equal(runningText(5_000, 1_000), "0s");
});

test("a remount keeps the first start time", () => {
  const clock = createToolStartClock();

  assert.equal(clock.begin("a", 100), 100);
  assert.equal(clock.begin("a", 900), 100);
  assert.equal(clock.begin("b", 900), 900);
});

function fakeEnv() {
  const state = { timers: 0, now: 0, hidden: false, visible: () => {}, fire: () => {} };
  const env: TickerEnv = {
    every(run) {
      state.timers += 1;
      state.fire = run;

      return () => {
        state.timers -= 1;
      };
    },
    hidden: () => state.hidden,
    now: () => state.now,
    onVisibility(run) {
      state.visible = run;

      return () => {};
    },
  };

  return { env, state };
}

test("one interval serves all listeners and stops with the last", () => {
  const { env, state } = fakeEnv();
  const ticker = createTicker(env);
  const stopA = ticker.subscribe(() => {});
  const stopB = ticker.subscribe(() => {});

  assert.equal(state.timers, 1);
  stopA();
  assert.equal(state.timers, 1);
  stopB();
  assert.equal(state.timers, 0);
});

test("ticks reach listeners and move the snapshot", () => {
  const { env, state } = fakeEnv();
  const ticker = createTicker(env);
  let heard = 0;

  ticker.subscribe(() => {
    heard += 1;
  });

  state.now = 5_000;
  state.fire();
  assert.equal(ticker.snapshot(), 5_000);
  assert.equal(heard, 2);
});

test("a hidden tab holds no interval until it shows again", () => {
  const { env, state } = fakeEnv();

  state.hidden = true;

  const ticker = createTicker(env);

  ticker.subscribe(() => {});
  assert.equal(state.timers, 0);

  state.hidden = false;
  state.visible();
  assert.equal(state.timers, 1);

  state.hidden = true;
  state.visible();
  assert.equal(state.timers, 0);
});
