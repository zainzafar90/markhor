import assert from "node:assert/strict";
import { test } from "node:test";

import { askFromSummary, canDecide, resolveAsk, type ChatAsk } from "./chat-ask.ts";

const FETCHED: ChatAsk = { kind: "approval", approvalId: "from-blocks", summary: "old" };

test("a summary ask maps to the card shape", () => {
  assert.deepEqual(askFromSummary({ kind: "approval", approval_id: "a1", summary: "run ls" }), {
    kind: "approval",
    approvalId: "a1",
    summary: "run ls",
  });
  assert.deepEqual(askFromSummary({ kind: "question", question_id: "q1", summary: "Which?" }), {
    kind: "question",
    summary: "Which?",
  });
});

test("a label alone cannot be decided; matching detail enables it", () => {
  const label: ChatAsk = { kind: "approval", approvalId: "a1", summary: "Run a command" };
  const detail: ChatAsk = { kind: "approval", approvalId: "a1", summary: "touch x" };
  const other: ChatAsk = { kind: "approval", approvalId: "a2", summary: "newer" };

  assert.equal(resolveAsk(label, null), label);
  assert.equal(canDecide(null), false);
  assert.equal(resolveAsk(label, detail), detail);
  assert.equal(canDecide(detail), true);
  assert.equal(resolveAsk(label, other), other);
});

test("an older server's missing ask falls back to the fetched one", () => {
  assert.equal(resolveAsk(undefined, FETCHED), FETCHED);
  assert.equal(resolveAsk(undefined, null), null);
});
