import assert from "node:assert/strict";
import { test } from "node:test";

import { createEnumSetting } from "./feel-enum-setting.ts";

const setting = createEnumSetting("markhor.test.feel", ["a", "b"] as const, "a");

test("a listed value reads back", () => {
  assert.equal(setting.parse("b"), "b");
});

test("absent or unknown reads as the fallback", () => {
  assert.equal(setting.parse(null), "a");
  assert.equal(setting.parse("c"), "a");
  assert.equal(setting.parse(""), "a");
});
