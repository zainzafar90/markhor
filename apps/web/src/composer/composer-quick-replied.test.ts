import assert from "node:assert/strict";
import { test } from "node:test";

import { hasReplied, offersQuickReply } from "./composer-quick-replied.ts";

test("a chat not yet loaded or with no output has not replied", () => {
  assert.equal(hasReplied(null), false);
  assert.equal(hasReplied({ output_seq: 0 }), false);
});

test("a chat with finished or needs-you output has replied", () => {
  assert.equal(hasReplied({ output_seq: 12 }), true);
});

test("the answer reads only the summary, never the loaded transcript window", () => {
  const summary = { output_seq: 12 };

  assert.equal(hasReplied(summary), hasReplied({ ...summary }));
});

const FINISHED = { output_seq: 12, status: "idle", attention: null } as const;

test("a finished reply offers the chips", () => {
  assert.equal(offersQuickReply(FINISHED), true);
  assert.equal(offersQuickReply({ ...FINISHED, last_run_outcome: { status: "completed" } }), true);
});

test("a pending approval or question hides the chips", () => {
  assert.equal(offersQuickReply({ ...FINISHED, attention: "approval" }), false);
  assert.equal(offersQuickReply({ ...FINISHED, attention: "question" }), false);
  assert.equal(offersQuickReply({ ...FINISHED, status: "needs_attention" }), false);
});

test("a failed last run hides the chips, seen or not", () => {
  assert.equal(offersQuickReply({ ...FINISHED, last_run_outcome: { status: "failed" } }), false);
  assert.equal(
    offersQuickReply({ ...FINISHED, status: "paused", last_run_outcome: { status: "failed" } }),
    false,
  );
});

test("an unloaded chat offers no chips", () => {
  assert.equal(offersQuickReply(null), false);
});
