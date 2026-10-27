import assert from "node:assert/strict";
import { test } from "node:test";

import { createSubscribers } from "./store-subscribers.ts";

test("every subscriber hears a notify until it unsubscribes", () => {
  const subscribers = createSubscribers();
  let first = 0;
  let second = 0;
  const stop = subscribers.subscribe(() => {
    first += 1;
  });

  subscribers.subscribe(() => {
    second += 1;
  });
  subscribers.notify();
  stop();
  subscribers.notify();

  assert.deepEqual([first, second], [1, 2]);
});

test("clear drops every subscriber", () => {
  const subscribers = createSubscribers();
  let heard = 0;

  subscribers.subscribe(() => {
    heard += 1;
  });
  subscribers.clear();
  subscribers.notify();

  assert.equal(heard, 0);
});
