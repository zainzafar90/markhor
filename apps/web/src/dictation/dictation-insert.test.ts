import assert from "node:assert/strict";
import { test } from "node:test";

import { planInsert } from "./dictation-insert.ts";

test("speech lands where the cursor was when the take began", () => {
  const plan = planInsert(
    { draft: "fix the bug", start: 7, end: 7 },
    "fix the bug",
    "failing test in",
  );

  assert.deepEqual(plan, {
    kind: "at-cursor",
    text: "fix the failing test in bug",
    caret: 7 + " failing test in".length,
  });
});

test("speech at the end of a draft is spaced from the last word", () => {
  const plan = planInsert({ draft: "hello", start: 5, end: 5 }, "hello", "world");

  assert.equal(plan?.text, "hello world");
});

test("speech into an empty draft adds no stray space", () => {
  const plan = planInsert({ draft: "", start: 0, end: 0 }, "", "hello world");

  assert.deepEqual(plan, { kind: "at-cursor", text: "hello world", caret: 11 });
});

test("a selection is replaced by the speech", () => {
  const plan = planInsert({ draft: "say foo now", start: 4, end: 7 }, "say foo now", "bar");

  assert.equal(plan?.text, "say bar now");
});

test("an empty result never erases a selection", () => {
  assert.equal(planInsert({ draft: "say foo now", start: 4, end: 7 }, "say foo now", ""), null);
  assert.equal(planInsert({ draft: "say foo now", start: 4, end: 7 }, "say foo now", "  \n"), null);
});

test("a draft typed on during the take gets the speech at the end, not dropped", () => {
  const plan = planInsert({ draft: "fix", start: 3, end: 3 }, "fix the bug", "please");

  assert.deepEqual(plan, { kind: "at-end", text: "fix the bug please", caret: 18 });
});

test("a draft changed elsewhere still keeps the speech, even over a selection", () => {
  const plan = planInsert({ draft: "say foo now", start: 4, end: 7 }, "something else", "bar");

  assert.deepEqual(plan, { kind: "at-end", text: "something else bar", caret: 18 });
});

test("a draft cleared during the take takes the speech without a leading space", () => {
  const plan = planInsert({ draft: "old text", start: 8, end: 8 }, "", "new words");

  assert.deepEqual(plan, { kind: "at-end", text: "new words", caret: 9 });
});

test("speech keeps a newline break instead of adding a space after it", () => {
  const plan = planInsert({ draft: "line one\n", start: 9, end: 9 }, "line one\n", "line two");

  assert.equal(plan?.text, "line one\nline two");
});

test("speech inserted mid-sentence does not glue to the next word", () => {
  const plan = planInsert({ draft: "ab cd", start: 3, end: 3 }, "ab cd", "x");

  assert.equal(plan?.text, "ab x cd");
});
