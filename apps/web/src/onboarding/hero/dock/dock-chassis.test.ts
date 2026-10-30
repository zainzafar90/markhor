import assert from "node:assert/strict";
import { test } from "node:test";

import { chassisPlan, socketX } from "./dock-chassis.ts";

const KEY_HALF = 24;

for (const count of [1, 4, 9]) {
  test(`${count} keys are evenly spaced and inside the chassis`, () => {
    const plan = chassisPlan(count);
    const xs = Array.from({ length: count }, (_, i) => socketX(i, count));

    xs.forEach((x, i) => {
      assert.ok(x - KEY_HALF >= plan.x, "left edge inside");
      assert.ok(x + KEY_HALF <= plan.x + plan.w, "right edge inside");

      if (i > 0) {
        assert.equal(x - (xs[i - 1] ?? 0), 56);
      }
    });
    assert.ok(Math.abs((xs[0] ?? 0) + (xs.at(-1) ?? 0)) < 1e-9, "centred");
  });
}
