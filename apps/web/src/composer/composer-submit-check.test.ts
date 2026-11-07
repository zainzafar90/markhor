import assert from "node:assert/strict";
import { test } from "node:test";

import { TOO_LONG, checkQueue } from "./composer-submit-check.ts";

test("an unsendable composer is skipped so nothing is declined", () => {
  assert.deepEqual(checkQueue(false, "hi"), { kind: "skip" });
});

test("oversized text errors before any decline", () => {
  assert.deepEqual(checkQueue(true, "x".repeat(2_000_000)), { kind: "error", message: TOO_LONG });
});

test("valid text passes", () => {
  assert.deepEqual(checkQueue(true, "hi"), { kind: "ok" });
});
