import assert from "node:assert/strict";
import { test } from "node:test";

import { parseFrameReply } from "./rich-diagram-protocol.ts";

test("the four reply shapes parse exactly", () => {
  assert.deepEqual(parseFrameReply({ type: "ready" }), { type: "ready" });
  assert.deepEqual(parseFrameReply({ type: "done", id: 3, svg: "<svg/>" }), {
    type: "done",
    id: 3,
    svg: "<svg/>",
  });
  assert.deepEqual(parseFrameReply({ type: "failed", id: 3, reason: "bad" }), {
    type: "failed",
    id: 3,
    reason: "bad",
  });
  assert.deepEqual(parseFrameReply({ type: "gone", reason: "no engine" }), {
    type: "gone",
    reason: "no engine",
  });
});

test("anything else from the frame is dropped, so a hostile frame cannot steer the host", () => {
  for (const data of [
    null,
    "done",
    42,
    { type: "done", id: "3", svg: "<svg/>" },
    { type: "done", id: 3 },
    { type: "done", id: 3, svg: 7 },
    { type: "failed", id: 3 },
    { type: "other", id: 3 },
    { id: 3 },
    [],
  ]) {
    assert.equal(parseFrameReply(data), null, JSON.stringify(data));
  }
});

test("a long reason is cut, so the frame cannot flood the page with text", () => {
  const reply = parseFrameReply({ type: "failed", id: 1, reason: "x".repeat(5_000) });

  assert.ok(reply?.type === "failed" && reply.reason.length === 200);
});
