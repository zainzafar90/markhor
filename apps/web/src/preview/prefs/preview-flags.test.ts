import assert from "node:assert/strict";
import { test } from "node:test";

import { createFlagStore } from "../../markdown/rich/rich-flag-store.ts";
import { memoryStorage } from "../../send/send-test-kit.ts";

test("a preview flag is off until set and clears when turned off", () => {
  const storage = memoryStorage();
  const flag = createFlagStore("markhor.preview.lone-hold", () => storage);

  assert.equal(flag.get(), false);
  assert.equal(flag.set(true), true);
  assert.equal(storage.getItem("markhor.preview.lone-hold"), "1");
  flag.set(false);
  assert.equal(storage.getItem("markhor.preview.lone-hold"), null);
});
