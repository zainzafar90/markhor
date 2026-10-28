import assert from "node:assert/strict";
import { mock, test } from "node:test";

import { paintSpans } from "./find-range-spans.ts";

test("the selected offscreen match survives the visible paint cutoff", () => {
  const spans = [...paintSpans("hit hit hit", /hit/giu, [{ start: 0, end: 3 }], 2, { at: 0 })];

  assert.deepEqual(spans, [
    { start: 0, end: 3, selected: false },
    { start: 8, end: 11, selected: true },
  ]);
});

test("a phrase starting offscreen still paints its visible ending", () => {
  const spans = [
    ...paintSpans("prefix phrase", /prefix\s+phrase/giu, [{ start: 7, end: 13 }], null, { at: 0 }),
  ];

  assert.deepEqual(spans, [{ start: 0, end: 13, selected: false }]);
});

test("a selected occurrence keeps its index across searchable roots", () => {
  const cursor = { at: 0 };

  assert.equal(
    [...paintSpans("hit", /hit/giu, [{ start: 0, end: 3 }], 1, cursor)][0]?.selected,
    false,
  );
  assert.equal(
    [...paintSpans("hit", /hit/giu, [{ start: 0, end: 3 }], 1, cursor)][0]?.selected,
    true,
  );
});

test("cached paint near the end does not rescan offscreen matches", () => {
  const text = "hit ".repeat(100_000);
  const spans = Array.from({ length: 100_000 }, (_, at) => ({ start: at * 4, end: at * 4 + 3 }));
  const original = RegExp.prototype.exec;
  let searches = 0;

  const tracker = mock.method(RegExp.prototype, "exec", function (this: RegExp, value: string) {
    searches += 1;

    return original.call(this, value);
  });

  let painted;

  try {
    painted = [
      ...paintSpans(text, /hit/giu, [{ start: 399_996, end: 400_000 }], 0, { at: 0 }, spans),
    ];
  } finally {
    tracker.mock.restore();
  }

  assert.deepEqual(painted, [
    { start: 0, end: 3, selected: true },
    { start: 399_996, end: 399_999, selected: false },
  ]);
  assert.equal(searches, 0);
});
