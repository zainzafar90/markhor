import assert from "node:assert/strict";
import { test } from "node:test";

import { createHold, createLineDrag } from "./pr-line-press.ts";

const wait = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

test("a finger held on a line starts the comment after the delay", async () => {
  let held = 0;
  const hold = createHold(() => (held += 1), 10);

  hold.start("touch");
  await wait(40);

  assert.equal(held, 1);
});

test("a mouse press never starts a comment, the plus button does that", async () => {
  let held = 0;
  const hold = createHold(() => (held += 1), 10);

  hold.start("mouse");
  await wait(40);

  assert.equal(held, 0);
});

test("lifting the finger early cancels the hold so a scroll or tap is not a comment", async () => {
  let held = 0;
  const hold = createHold(() => (held += 1), 20);

  hold.start("touch");
  hold.cancel();
  await wait(50);

  assert.equal(held, 0);
});

test("dragging to another line resets the anchor then extends the review selection", () => {
  const drag = createLineDrag();
  const calls: string[] = [];
  const first = {};
  const last = {};

  drag.start(1, first, () => calls.push("anchor"));
  assert.equal(calls.length, 0);
  drag.finish(1, last, () => calls.push("head"));
  assert.deepEqual(calls, ["anchor", "head"]);
});

test("a single-line press selects once and cancellation never selects", () => {
  const drag = createLineDrag();
  const row = {};
  let selections = 0;

  drag.start(1, row, () => (selections += 1));
  drag.finish(2, row, () => (selections += 1));
  assert.equal(selections, 0);
  drag.finish(1, row, () => (selections += 1));
  assert.equal(selections, 1);
  drag.start(1, row, () => (selections += 1));
  drag.cancel();
  drag.finish(1, row, () => (selections += 1));
  assert.equal(selections, 1);
});
