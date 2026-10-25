import assert from "node:assert/strict";
import { test } from "node:test";

import { createFindCentering } from "./find-centering.ts";

test("count notifications cannot restart a completed scroll to the same target", () => {
  const centering = createFindCentering();

  centering.sync(1);
  assert.equal(centering.offset(1, 80), 80);
  assert.equal(centering.offset(1, null), null);
  centering.sync(1);
  assert.equal(centering.offset(1, -200), null, "manual scrolling stays put after a count update");
  centering.sync(2);
  assert.equal(centering.offset(2, -200), -200, "a new step still centres");
});

test("count notifications cannot reset the retry budget for a growing row", () => {
  const centering = createFindCentering();
  let scrolls = 0;

  for (let frame = 0; frame < 20; frame += 1) {
    centering.sync(1);

    if (centering.offset(1, 80) !== null) {
      scrolls += 1;
    }
  }

  assert.equal(scrolls, 12);
});

test("clearing the target cancels an unfinished centering operation", () => {
  const centering = createFindCentering();

  centering.sync(1);
  centering.sync(null);
  assert.equal(centering.offset(1, 80), null);
});
