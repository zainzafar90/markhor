import assert from "node:assert/strict";
import { test } from "node:test";

import { createFlagStore } from "../../markdown/rich/rich-flag-store.ts";
import { memoryStorage } from "../../send/send-test-kit.ts";
import { opensInPane } from "./preview-flags.ts";

test("a preview flag is off until set and clears when turned off", () => {
  const storage = memoryStorage();
  const flag = createFlagStore("markhor.preview.lone-hold", () => storage);

  assert.equal(flag.get(), false);
  assert.equal(flag.set(true), true);
  assert.equal(storage.getItem("markhor.preview.lone-hold"), "1");
  flag.set(false);
  assert.equal(storage.getItem("markhor.preview.lone-hold"), null);
});

test("only a plain left click opens in the pane, and only when on", () => {
  const plain = { button: 0, metaKey: false, ctrlKey: false, shiftKey: false, altKey: false };

  assert.equal(opensInPane(true, plain), true);
  assert.equal(opensInPane(false, plain), false);
  assert.equal(opensInPane(true, { ...plain, button: 1 }), false);
  assert.equal(opensInPane(true, { ...plain, metaKey: true }), false);
  assert.equal(opensInPane(true, { ...plain, ctrlKey: true }), false);
  assert.equal(opensInPane(true, { ...plain, shiftKey: true }), false);
});

test("an alt click keeps its browser meaning", () => {
  const click = { button: 0, metaKey: false, ctrlKey: false, shiftKey: false, altKey: true };

  assert.equal(opensInPane(true, click), false);
});
