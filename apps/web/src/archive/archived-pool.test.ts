import assert from "node:assert/strict";
import test from "node:test";

import { mapPool } from "./archived-pool.ts";

test("never runs more than the limit at once and keeps order", async () => {
  let live = 0;
  let peak = 0;
  const out = await mapPool([1, 2, 3, 4, 5, 6, 7, 8, 9], 4, async (n) => {
    live += 1;
    peak = Math.max(peak, live);
    await new Promise((resolve) => setImmediate(resolve));
    live -= 1;

    return n * 2;
  });

  assert.equal(peak, 4);
  assert.deepEqual(out, [2, 4, 6, 8, 10, 12, 14, 16, 18]);
});

test("an empty list resolves empty", async () => {
  assert.deepEqual(await mapPool([], 4, async (n: number) => n), []);
});
