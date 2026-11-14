import assert from "node:assert/strict";
import { test } from "node:test";

import { sameSpan, spanOf, withSelectionSpan } from "./transcript-selection-span.ts";

test("no selection leaves the window as it is", () => {
  assert.deepEqual(withSelectionSpan([4, 5, 6], null, 20), [4, 5, 6]);
});

test("a selection keeps its rows mounted after they scroll out", () => {
  assert.deepEqual(
    withSelectionSpan([10, 11, 12], { first: 2, last: 5 }, 20),
    [2, 3, 4, 5, 10, 11, 12],
  );
});

test("rows between the ends stay too, and the span never passes the count", () => {
  assert.deepEqual(withSelectionSpan([0], { first: 3, last: 40 }, 6), [0, 3, 4, 5]);
});

test("a huge selection is capped", () => {
  const rows = withSelectionSpan([], { first: 0, last: 5_000 }, 10_000);

  assert.equal(rows.length, 200);
});

test("span of mounted selected rows, and equality", () => {
  assert.equal(spanOf([]), null);
  assert.deepEqual(spanOf([7, 3, 5]), { first: 3, last: 7 });
  assert.equal(sameSpan({ first: 1, last: 2 }, { first: 1, last: 2 }), true);
  assert.equal(sameSpan({ first: 1, last: 2 }, null), false);
});
