import assert from "node:assert/strict";
import { test } from "node:test";

import {
  afterPop,
  afterPush,
  canGoBack,
  canGoForward,
  indexOfState,
  stampState,
} from "./history-position.ts";

test("a fresh page has nowhere to go", () => {
  const start = { index: 0, last: 0 };

  assert.equal(canGoBack(start), false);
  assert.equal(canGoForward(start), false);
});

test("pushing opens back, and going back opens forward", () => {
  const pushed = afterPush(afterPush({ index: 0, last: 0 }));

  assert.deepEqual(pushed, { index: 2, last: 2 });
  assert.equal(canGoBack(pushed), true);
  assert.equal(canGoForward(pushed), false);

  const back = afterPop(pushed, stampState(null, 1));

  assert.deepEqual(back, { index: 1, last: 2 });
  assert.equal(canGoForward(back), true);
});

test("a push after going back drops the forward entries", () => {
  const back = afterPop({ index: 3, last: 3 }, stampState(null, 1));

  assert.deepEqual(afterPush(back), { index: 2, last: 2 });
});

test("an entry without a stamp is the first entry", () => {
  assert.equal(indexOfState(null), 0);
  assert.equal(indexOfState({ other: 1 }), 0);
  assert.equal(indexOfState({ markhorHistoryIndex: -4 }), 0);
  assert.equal(afterPop({ index: 2, last: 2 }, null).index, 0);
});

test("stamping keeps the caller's state", () => {
  assert.deepEqual(stampState({ a: 1 }, 2), { a: 1, markhorHistoryIndex: 2 });
});
