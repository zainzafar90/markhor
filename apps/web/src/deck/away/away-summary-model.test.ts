import assert from "node:assert/strict";
import { test } from "node:test";

import { awayItems, changeLine } from "./away-summary-model.ts";
import * as summary from "./away-summary-model.ts";

test("pending decisions show their own complete summary instead of agent prose", () => {
  const ask = { kind: "approval", approvalId: "a", summary: "Delete " + "x".repeat(200) } as const;

  assert.equal(typeof summary.awayRowText, "function");
  assert.equal(summary.awayRowText(ask, "Harmless agent prose"), ask.summary);
  assert.equal(summary.awayRowText({ kind: "question", summary: "Which?" }, "Other"), "Which?");
  assert.equal(summary.awayRowText(null, "Done\nDetails"), "Done");
  assert.equal(summary.awayRowText(null, null), "No new words yet.");
});

test("the change line is the first non-empty line, trimmed", () => {
  assert.equal(changeLine("\n  Fixed the flaky test.  \nMore detail"), "Fixed the flaky test.");
  assert.equal(changeLine("   "), null);
  assert.equal(changeLine(null), null);
});

test("a long line is cut with an ellipsis", () => {
  const line = changeLine("x".repeat(300));

  assert.equal(line?.length, 140);
  assert.ok(line?.endsWith("…"));
});

test("entries for a chat that is gone are dropped", () => {
  const entry = { key: "mac:a", id: "a", envKey: "mac", reason: "asked" } as const;

  assert.deepEqual(awayItems([entry], []), []);
});
