import assert from "node:assert/strict";
import { test } from "node:test";

import { askView, type ChatAsk } from "./chat-ask.ts";

const LABEL: ChatAsk = { kind: "approval", approvalId: "a1", summary: "Run a command" };
const DETAIL: ChatAsk = { kind: "approval", approvalId: "a1", summary: "touch x" };

test("pages without the ask leave the label shown and nothing decidable", () => {
  assert.deepEqual(askView(LABEL, null), { ask: LABEL, decidable: false });
});

test("a fetched approval replaces the label and enables the actions", () => {
  assert.deepEqual(askView(LABEL, DETAIL), { ask: DETAIL, decidable: true });
});

test("a fetched question never enables Yes or No", () => {
  const question: ChatAsk = { kind: "question", summary: "Which?" };

  assert.equal(askView(undefined, question).decidable, false);
});
