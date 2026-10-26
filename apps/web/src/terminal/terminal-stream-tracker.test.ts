import assert from "node:assert/strict";
import { test } from "node:test";

import {
  acceptChunk,
  acceptSnapshot,
  newTracker,
  resumeOffset,
} from "./terminal-stream-tracker.ts";

const bytes = (text: string): Uint8Array => new TextEncoder().encode(text);

test("a chunk at the expected offset is written and moves the cursor", () => {
  const first = acceptChunk(newTracker(), { offset: 0, bytes: bytes("abc") });

  assert.equal(first.action.kind, "write");
  assert.equal(resumeOffset(first.tracker), 3);
});

test("a chunk that repeats old bytes writes only the new part", () => {
  const first = acceptChunk(newTracker(), { offset: 0, bytes: bytes("abc") });
  const second = acceptChunk(first.tracker, { offset: 2, bytes: bytes("cde") });

  assert.equal(second.action.kind, "write");

  if (second.action.kind === "write") {
    assert.deepEqual(second.action.bytes, bytes("de"));
  }

  assert.equal(resumeOffset(second.tracker), 5);
});

test("a chunk entirely seen before is ignored so nothing prints twice", () => {
  const first = acceptChunk(newTracker(), { offset: 0, bytes: bytes("abc") });
  const again = acceptChunk(first.tracker, { offset: 0, bytes: bytes("abc") });

  assert.equal(again.action.kind, "ignore");
  assert.equal(resumeOffset(again.tracker), 3);
});

test("a chunk past the cursor is a gap, so the stream must reconnect", () => {
  const first = acceptChunk(newTracker(), { offset: 0, bytes: bytes("abc") });
  const gap = acceptChunk(first.tracker, { offset: 10, bytes: bytes("x") });

  assert.equal(gap.action.kind, "gap");
  assert.equal(resumeOffset(gap.tracker), 3);
});

test("a snapshot resets the screen and continues from its offset", () => {
  const reset = acceptSnapshot({ offset: 5000, bytes: bytes("screen"), dropped: true });

  assert.equal(reset.action.kind, "reset");
  assert.equal(resumeOffset(reset.tracker), 5000);

  if (reset.action.kind === "reset") {
    assert.equal(reset.action.dropped, true);
  }
});

test("a new tracker asks for the start", () => {
  assert.equal(resumeOffset(newTracker()), 0);
});
