import assert from "node:assert/strict";
import { test } from "node:test";

import { createChatPreloader, type PreloadClock } from "./chat-preload.ts";

type FakeClock = PreloadClock & { advance(ms: number): void };

function fakeClock(): FakeClock {
  let now = 0;
  let nextId = 0;
  const timers = new Map<number, { at: number; run: () => void }>();

  return {
    setTimeout(run, ms) {
      nextId += 1;
      timers.set(nextId, { at: now + ms, run });
      return nextId;
    },
    clearTimeout(handle) {
      timers.delete(Number(handle));
    },
    advance(ms) {
      now += ms;

      for (const [id, timer] of timers) {
        if (timer.at <= now) {
          timers.delete(id);
          timer.run();
        }
      }
    },
  };
}

function loads(): {
  started: string[];
  finish(id: string): Promise<void>;
  load(id: string): Promise<void>;
} {
  const started: string[] = [];
  const done = new Map<string, () => void>();

  return {
    started,
    load(id) {
      started.push(id);
      return new Promise((resolve) => done.set(id, resolve));
    },
    async finish(id) {
      done.get(id)?.();
      /* let the finally handlers run */
      await new Promise((resolve) => setImmediate(resolve));
    },
  };
}

test("a hover starts the load only after 120 ms", () => {
  const clock = fakeClock();
  const fake = loads();
  const preloader = createChatPreloader({ load: fake.load, clock });

  preloader.hover("a");
  clock.advance(119);
  assert.deepEqual(fake.started, []);
  clock.advance(1);
  assert.deepEqual(fake.started, ["a"]);
});

test("leaving before 120 ms cancels the load", () => {
  const clock = fakeClock();
  const fake = loads();
  const preloader = createChatPreloader({ load: fake.load, clock });

  preloader.hover("a");
  clock.advance(60);
  preloader.leave("a");
  clock.advance(500);
  assert.deepEqual(fake.started, []);
});

test("at most 2 load at once; leaving drops a queued one", async () => {
  const clock = fakeClock();
  const fake = loads();
  const preloader = createChatPreloader({ load: fake.load, clock });

  for (const id of ["a", "b", "c", "d"]) {
    preloader.hover(id);
  }

  clock.advance(120);
  assert.deepEqual(fake.started, ["a", "b"]);

  preloader.leave("c");
  await fake.finish("a");
  assert.deepEqual(fake.started, ["a", "b", "d"]);
});

test("hovering a row twice loads it once", () => {
  const clock = fakeClock();
  const fake = loads();
  const preloader = createChatPreloader({ load: fake.load, clock });

  preloader.hover("a");
  preloader.hover("a");
  clock.advance(120);
  preloader.hover("a");
  clock.advance(120);
  assert.deepEqual(fake.started, ["a"]);
});

test("dispose cancels waiting hovers", () => {
  const clock = fakeClock();
  const fake = loads();
  const preloader = createChatPreloader({ load: fake.load, clock });

  preloader.hover("a");
  preloader.dispose();
  clock.advance(500);
  assert.deepEqual(fake.started, []);
});
