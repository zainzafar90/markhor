import assert from "node:assert/strict";
import { test } from "node:test";

import { createSaveQueue } from "./worktree-save-queue.ts";

type Patch = { a?: number; b?: number };

function setup() {
  const queue = createSaveQueue<Patch>((older, newer) => ({ ...older, ...newer }));
  const sent: Patch[] = [];
  const finishers: Array<(error: string | null) => void> = [];
  const send = (patch: Patch): Promise<string | null> => {
    sent.push(patch);

    return new Promise((resolve) => finishers.push(resolve));
  };

  return { queue, sent, finishers, send };
}

const tick = (): Promise<void> => new Promise((resolve) => setImmediate(resolve));

test("failed reports a saved error on any key and clears with a good save", async () => {
  const { queue, finishers, send } = setup();

  assert.equal(queue.failed(), false);
  queue.save("k", { a: 1 }, send);
  finishers[0]?.("refused");
  await tick();
  assert.equal(queue.failed(), true);

  queue.save("k", { a: 2 }, send);
  finishers[1]?.(null);
  await tick();
  assert.equal(queue.failed(), false);
});

test("a save made while one is pending waits, then sends merged", async () => {
  const { queue, sent, finishers, send } = setup();

  queue.save("k", { a: 1 }, send);
  queue.save("k", { b: 2 }, send);
  queue.save("k", { a: 3 }, send);
  assert.deepEqual(sent, [{ a: 1 }]);
  assert.deepEqual(queue.read("k").queued, { a: 3, b: 2 });

  finishers[0]?.(null);
  await tick();
  assert.deepEqual(sent, [{ a: 1 }, { a: 3, b: 2 }]);

  finishers[1]?.(null);
  await tick();
  assert.deepEqual(queue.read("k"), { inflight: null, queued: null, error: null });
});

test("a failed save keeps its error and still sends the queued edit", async () => {
  const { queue, sent, finishers, send } = setup();

  queue.save("k", { a: 1 }, send);
  queue.save("k", { b: 2 }, send);
  finishers[0]?.("no");
  await tick();
  assert.deepEqual(sent, [{ a: 1 }, { b: 2 }]);

  finishers[1]?.(null);
  await tick();
  assert.equal(queue.read("k").error, "no");
});

test("a new save after a failure clears the old error", async () => {
  const { queue, finishers, send } = setup();

  queue.save("k", { a: 1 }, send);
  finishers[0]?.("no");
  await tick();
  assert.equal(queue.read("k").error, "no");

  queue.save("k", { a: 2 }, send);
  assert.equal(queue.read("k").error, null);
});

test("keys do not share a queue", () => {
  const { queue, sent, send } = setup();

  queue.save("one", { a: 1 }, send);
  queue.save("two", { a: 2 }, send);
  assert.deepEqual(sent, [{ a: 1 }, { a: 2 }]);
});
