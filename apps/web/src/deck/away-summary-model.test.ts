import assert from "node:assert/strict";
import { test } from "node:test";

import { awayItems, changeLine } from "./away-summary-model.ts";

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
