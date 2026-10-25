import assert from "node:assert/strict";
import { test } from "node:test";

import {
  firstFrom,
  indexOf,
  matchList,
  NO_MATCHES,
  refAt,
  stepIndex,
  withLocal,
  withoutBlock,
} from "./find-matches.ts";

const LIST = matchList([10, 20, 30], [1, 3, 2]);

test("positions map to block and place, top to bottom", () => {
  assert.equal(LIST.total, 6);
  assert.deepEqual(refAt(LIST, 0), { ordinal: 10, k: 0 });
  assert.deepEqual(refAt(LIST, 3), { ordinal: 20, k: 2 });
  assert.deepEqual(refAt(LIST, 5), { ordinal: 30, k: 1 });
  assert.equal(refAt(LIST, 6), null);
});

test("a ref finds its position, and a vanished one clamps forward", () => {
  assert.equal(indexOf(LIST, { ordinal: 20, k: 1 }), 2);
  assert.equal(indexOf(LIST, { ordinal: 20, k: 9 }), 3);
  assert.equal(indexOf(LIST, { ordinal: 15, k: 0 }), 1);
  assert.equal(indexOf(LIST, { ordinal: 99, k: 0 }), 5);
  assert.equal(indexOf(NO_MATCHES, { ordinal: 1, k: 0 }), null);
});

test("next from the viewport starts at the first match at or after it, wrapping", () => {
  assert.equal(firstFrom(LIST, { ordinal: 20, skip: 0 }), 1);
  assert.equal(firstFrom(LIST, { ordinal: 21, skip: 0 }), 4);
  assert.equal(firstFrom(LIST, { ordinal: 31, skip: 0 }), 0);
  assert.equal(firstFrom(LIST, null), 0);
  assert.equal(firstFrom(NO_MATCHES, { ordinal: 5, skip: 0 }), null);
});

test("matches of the top block above the viewport are skipped", () => {
  assert.equal(firstFrom(LIST, { ordinal: 20, skip: 2 }), 3);
  assert.equal(firstFrom(LIST, { ordinal: 30, skip: 2 }), 0, "past the last wraps");
});

test("stepping wraps both ways", () => {
  assert.equal(stepIndex(5, 6, 1), 0);
  assert.equal(stepIndex(0, 6, -1), 5);
});

test("local counts replace server counts from the floor up, and add new blocks", () => {
  const merged = withLocal(
    LIST,
    20,
    new Map([
      [20, 4],
      [30, 0],
      [40, 1],
    ]),
  );

  assert.deepEqual(merged.ordinals, [10, 20, 40]);
  assert.deepEqual(merged.counts, [1, 4, 1]);
  assert.equal(merged.total, 6);
});

test("server blocks above the floor stay when they are not loaded here", () => {
  assert.deepEqual(withLocal(LIST, 20, new Map([[50, 2]])).ordinals, [10, 20, 30, 50]);
});

test("a block gone from the server leaves the list", () => {
  assert.deepEqual(withoutBlock(LIST, 20).counts, [1, 2]);
});
