import assert from "node:assert/strict";
import { test } from "node:test";

import { mergeEarlierSteer } from "./steer-restore.ts";

test("an empty box gets the earlier steer", () => {
  assert.equal(mergeEarlierSteer("", "first"), "first");
});

test("newer text stays below the earlier steer", () => {
  assert.equal(mergeEarlierSteer("second", "first"), "first\n\nsecond");
});

test("the same text is not doubled", () => {
  assert.equal(mergeEarlierSteer("first", "first"), "first");
});
