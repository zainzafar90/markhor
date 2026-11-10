import assert from "node:assert/strict";
import { test } from "node:test";

import { autoOpenStop } from "./preview-auto-open.ts";

const HOME = { port: 3000, path: "/app" };

test("a running home server wins over a lone one", () => {
  assert.deepEqual(autoOpenStop(HOME, [3000, 4000], 4000), HOME);
});

test("a home server that is not running falls back to the lone server", () => {
  assert.deepEqual(autoOpenStop(HOME, [4000], 4000), { port: 4000, path: "/" });
});

test("nothing to open reads as null", () => {
  assert.equal(autoOpenStop(null, [3000, 4000], null), null);
  assert.equal(autoOpenStop(HOME, [], null), null);
});
