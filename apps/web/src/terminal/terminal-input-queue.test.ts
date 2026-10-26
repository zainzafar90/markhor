import assert from "node:assert/strict";
import { test } from "node:test";

import {
  createInputQueue,
  enqueueInput,
  MAX_QUEUED_BYTES,
  MAX_WRITE_BYTES,
  nextWrite,
  settleReply,
} from "./terminal-input-queue.ts";

const bytes = (count: number): Uint8Array => new Uint8Array(count).fill(97);

test("a write above 64 KiB is split so each request fits the server limit", () => {
  const added = enqueueInput(createInputQueue("c1"), bytes(MAX_WRITE_BYTES * 2 + 10));

  assert.equal(added.kind, "queued");

  if (added.kind === "queued") {
    assert.deepEqual(
      added.queue.writes.map((write) => [write.seq, write.data.length]),
      [
        [0, MAX_WRITE_BYTES],
        [1, MAX_WRITE_BYTES],
        [2, 10],
      ],
    );
  }
});

test("input past 256 KiB is refused whole instead of being cut", () => {
  const full = enqueueInput(createInputQueue("c1"), bytes(MAX_QUEUED_BYTES));

  assert.equal(full.kind, "queued");

  if (full.kind === "queued") {
    assert.equal(enqueueInput(full.queue, bytes(1)).kind, "full");
  }
});

test("a failed send leaves the same write first so the retry reuses its number", () => {
  const added = enqueueInput(createInputQueue("c1"), bytes(5));

  if (added.kind !== "queued") {
    assert.fail("expected queued");
  }

  assert.equal(nextWrite(added.queue)?.seq, 0);
  assert.equal(nextWrite(added.queue)?.seq, 0);
});

test("a reply drops the writes the server has applied", () => {
  let queue = createInputQueue("c1");

  for (const size of [3, 4, 5]) {
    const added = enqueueInput(queue, bytes(size));

    if (added.kind === "queued") {
      queue = added.queue;
    }
  }

  const settled = settleReply(queue, { applied: true, next_seq: 2 });

  assert.equal(settled.kind, "continue");
  assert.deepEqual(
    settled.queue.writes.map((write) => write.seq),
    [2],
  );
});

test("a repeat that was not applied still drops the write it duplicated", () => {
  const added = enqueueInput(createInputQueue("c1"), bytes(3));

  if (added.kind !== "queued") {
    assert.fail("expected queued");
  }

  const settled = settleReply(added.queue, { applied: false, next_seq: 1 });

  assert.deepEqual(settled.queue.writes, []);
});

test("a server that lost its place gets a fresh client id and renumbered writes", () => {
  let queue = createInputQueue("old");

  for (const size of [3, 4]) {
    const added = enqueueInput(queue, bytes(size));

    if (added.kind === "queued") {
      queue = added.queue;
    }
  }

  const acked = settleReply(queue, { applied: true, next_seq: 1 });
  const gap = settleReply(acked.queue, { applied: false, next_seq: 0 });

  assert.equal(gap.kind, "restarted");
  assert.notEqual(gap.queue.clientId, "old");
  assert.deepEqual(
    gap.queue.writes.map((write) => [write.seq, write.data.length]),
    [[0, 4]],
  );
});

function queueOf(sizes: number[]): ReturnType<typeof createInputQueue> {
  let queue = createInputQueue("c1");

  for (const size of sizes) {
    const added = enqueueInput(queue, bytes(size));

    if (added.kind === "queued") {
      queue = added.queue;
    }
  }

  return queue;
}

test("after an ack the unsent writes merge into one numbered after the acked", () => {
  const settled = settleReply(queueOf([3, 4, 5]), { applied: true, next_seq: 1 });

  assert.deepEqual(
    settled.queue.writes.map((write) => [write.seq, write.data.length]),
    [[1, 9]],
  );
  assert.equal(settled.queue.nextSeq, 2);
  assert.equal(settled.queue.bytes, 9);
});

test("merged writes stay within the server request limit", () => {
  const settled = settleReply(queueOf([1, MAX_WRITE_BYTES, 10]), { applied: true, next_seq: 1 });

  assert.deepEqual(
    settled.queue.writes.map((write) => [write.seq, write.data.length]),
    [
      [1, MAX_WRITE_BYTES],
      [2, 10],
    ],
  );
  assert.equal(settled.queue.bytes, MAX_WRITE_BYTES + 10);
});

test("a repeat that acknowledges nothing leaves the queue as it was", () => {
  const queue = queueOf([3, 4]);
  const settled = settleReply(queue, { applied: false, next_seq: 0 });

  assert.equal(settled.queue, queue);
});

test("the byte count follows enqueue and ack without re-summing", () => {
  const queue = queueOf([3, 4, 5]);

  assert.equal(queue.bytes, 12);
  assert.equal(settleReply(queue, { applied: true, next_seq: 3 }).queue.bytes, 0);
});
