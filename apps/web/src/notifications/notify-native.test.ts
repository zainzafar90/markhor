import assert from "node:assert/strict";
import { test } from "node:test";

import { nativeNoticeLine } from "./notify-native.ts";
import { notifyState } from "./notify-setting.ts";

test("the desktop app is native whatever the browser API or address says", () => {
  assert.equal(notifyState(null, false, false, true), "native");
  assert.equal(notifyState("denied", true, false, true), "native");
  assert.equal(notifyState("granted", true, true, true), "native");
});

test("the native line names the Mac only on a Mac", () => {
  assert.equal(nativeNoticeLine(true), "Markhor tells you on this Mac when a chat needs you.");
  assert.equal(
    nativeNoticeLine(false),
    "Markhor tells you on this computer when a chat needs you.",
  );
});
