import assert from "node:assert/strict";
import test from "node:test";

import { navigationPace } from "./bench-navigation-pace.ts";

test("full switch samples retain their count without flooding history", async () => {
  let now = 0;
  const waits: number[] = [];
  const pause = navigationPace({
    now: () => now,
    wait: async (ms) => {
      waits.push(ms);
      now += ms;
    },
  });

  for (let sample = 0; sample < 200; sample += 1) {
    await pause();
    now += 20;
  }

  assert.deepEqual(waits, [8_400, 8_400]);
  assert.equal(now, 20_800);
});

test("slow and quick runs incur no pacing wait", async () => {
  let now = 0;
  const pause = navigationPace({
    now: () => now,
    wait: async () => assert.fail("already below the history limit"),
  });

  for (let sample = 0; sample < 200; sample += 1) {
    await pause();
    now += 150;
  }
});
