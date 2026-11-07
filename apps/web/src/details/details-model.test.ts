import assert from "node:assert/strict";
import { test } from "node:test";

import { todoRingStatus } from "./details-model.ts";

test("to-do statuses map to ring statuses", () => {
  assert.equal(todoRingStatus("pending"), "queued");
  assert.equal(todoRingStatus("in_progress"), "working");
  assert.equal(todoRingStatus("completed"), "done");
});
