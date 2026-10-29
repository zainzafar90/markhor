import assert from "node:assert/strict";
import { test } from "node:test";

import { askFromSummary, resolveAsk, type ChatAsk } from "./chat-ask.ts";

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

test("the summary's ask wins over a fetched one", () => {
  const fromRow: ChatAsk = { kind: "approval", approvalId: "a1", summary: "run ls" };

  assert.equal(resolveAsk(fromRow, FETCHED), fromRow);
});

test("an older server's missing ask falls back to the fetched one", () => {
  assert.equal(resolveAsk(undefined, FETCHED), FETCHED);
  assert.equal(resolveAsk(undefined, null), null);
});
