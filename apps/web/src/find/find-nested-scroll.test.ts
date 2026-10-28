import assert from "node:assert/strict";
import { test } from "node:test";

import { revealOffset } from "./find-nested-scroll.ts";

test("a clipped find match reveals in both nested scroll axes", () => {
  assert.deepEqual(
    revealOffset(
      { top: 180, bottom: 200, left: 300, right: 340 },
      { top: 0, bottom: 100, left: 0, right: 200 },
    ),
    { top: 140, left: 220 },
  );
});

test("a visible match leaves its nested scroller alone", () => {
  assert.deepEqual(
    revealOffset(
      { top: 10, bottom: 30, left: 10, right: 40 },
      { top: 0, bottom: 100, left: 0, right: 200 },
    ),
    { top: 0, left: 0 },
  );
});
