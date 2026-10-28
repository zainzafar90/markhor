import assert from "node:assert/strict";
import { test } from "node:test";

import { parseRoundness } from "./roundness-store.ts";

test("a saved roundness reads back", () => {
  assert.equal(parseRoundness("sharp"), "sharp");
  assert.equal(parseRoundness("soft"), "soft");
  assert.equal(parseRoundness("round"), "round");
});

test("absent or unknown roundness reads as round", () => {
  assert.equal(parseRoundness(null), "round");
  assert.equal(parseRoundness(""), "round");
  assert.equal(parseRoundness("square"), "round");
});
