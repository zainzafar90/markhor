import assert from "node:assert/strict";
import test from "node:test";

import { parseKept } from "./shelve-keep-store.ts";
import { keepOpenPrsSetting, shelveAfterMs, shelveAfterSetting } from "./shelve-settings.ts";

test("shelve days default to three, accept never and reject junk", () => {
  assert.equal(shelveAfterSetting.parse(null), "3");
  assert.equal(shelveAfterSetting.parse("5"), "3");
  assert.equal(shelveAfterSetting.parse("14"), "14");
  assert.equal(shelveAfterSetting.parse("never"), "never");
});

test("shelve days convert to milliseconds and never waits forever", () => {
  assert.equal(shelveAfterMs("1"), 86_400_000);
  assert.equal(shelveAfterMs("7"), 7 * 86_400_000);
  assert.equal(shelveAfterMs("never"), Number.POSITIVE_INFINITY);
});

test("open PR chats are kept by default", () => {
  assert.equal(keepOpenPrsSetting.parse(null), "on");
  assert.equal(keepOpenPrsSetting.parse("off"), "off");
  assert.equal(keepOpenPrsSetting.parse("junk"), "on");
});

test("kept chats read back as a set and damaged storage reads as none", () => {
  assert.deepEqual([...parseKept('["mac:a","mac:b"]')], ["mac:a", "mac:b"]);
  assert.deepEqual([...parseKept('["mac:a",3]')], ["mac:a"]);
  assert.equal(parseKept("not json").size, 0);
  assert.equal(parseKept(null).size, 0);
});
