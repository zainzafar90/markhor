import assert from "node:assert/strict";
import { test } from "node:test";

import { finiteExits } from "./use-menu-exit.ts";

function motion(iterations: number): Animation {
  return {
    effect: { getComputedTiming: () => ({ iterations }) },
    finished: Promise.resolve(),
  } as unknown as Animation;
}

test("closing waits for finite animations and skips endless ones", () => {
  assert.equal(finiteExits([motion(1), motion(Infinity), motion(3)]).length, 2);
  assert.equal(finiteExits([motion(Infinity)]).length, 0);
});
