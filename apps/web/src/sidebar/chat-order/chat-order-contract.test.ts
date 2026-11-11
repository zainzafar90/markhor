import assert from "node:assert/strict";
import { test } from "node:test";

import {
  readConversationMarks,
  readMarkChange,
} from "../../contract/conversation/conversation-marks-contract.ts";

const A = "01a1c91b-22e5-73d0-b035-072b11f4e920";
const B = "01a1c91b-22e5-73d0-b035-072b11f4e921";

test("marks read an optional order and omit it when absent", () => {
  const base = { seen_seq: 1, pinned: false, snooze: null };

  assert.deepEqual(readConversationMarks({ ...base, order: 2048 }, "marks"), {
    ...base,
    order: 2048,
  });
  assert.deepEqual(readConversationMarks(base, "marks"), base);
  assert.throws(() => readConversationMarks({ ...base, order: -1 }, "marks"));
});

test("a move change needs a place and uuid ids", () => {
  const move = { mark: "move", target: A, place: "after" };

  assert.deepEqual(readMarkChange(move), move);
  assert.deepEqual(readMarkChange({ ...move, target: B }), { ...move, target: B });
  assert.throws(() => readMarkChange({ ...move, place: "beside" }));
  assert.throws(() => readMarkChange({ ...move, target: "nope" }));
});
