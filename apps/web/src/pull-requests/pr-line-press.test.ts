import assert from "node:assert/strict";
import { test } from "node:test";

import { createHold } from "./pr-line-press.ts";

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
