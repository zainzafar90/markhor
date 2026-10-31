import assert from "node:assert/strict";
import { test } from "node:test";

import { prWriteAllowed } from "./pr-write-allowed.ts";

test("an already-open confirmation cannot write after going offline", () => {
  assert.equal(prWriteAllowed(false, false), false);
  assert.equal(prWriteAllowed(true, true), false);
  assert.equal(prWriteAllowed(true, false), true);
});
