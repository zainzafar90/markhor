import assert from "node:assert/strict";
import { test } from "node:test";

import {
  MOBILE_SHELL_NOTE,
  SAFARI_NOTE,
  BROWSER_NOTE,
  canPlayPagesHere,
  pageLeakNote,
} from "./page-shell-gate.ts";

const SAFARI =
  "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.5 Safari/605.1.15";
const IPHONE_SAFARI =
  "Mozilla/5.0 (iPhone; CPU iPhone OS 26_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.4 Mobile/15E148 Safari/604.1";
const IPHONE_CHROME =
  "Mozilla/5.0 (iPhone; CPU iPhone OS 26_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/142.0 Mobile/15E148 Safari/604.1";
const CHROME =
  "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.0.0 Safari/537.36";
const FIREFOX =
  "Mozilla/5.0 (Macintosh; Intel Mac OS X 15.5; rv:150.0) Gecko/20100101 Firefox/150.0";
const MAC_APP =
  "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)";

function withWindow(value: unknown, check: () => void): void {
  const previous = Reflect.get(globalThis, "window");

  Reflect.set(globalThis, "window", value);

  try {
    check();
  } finally {
    Reflect.set(globalThis, "window", previous);
  }
}

test("the Tauri phone shells never play pages", () => {
  withWindow({ __markhorShell: { mobile: true } }, () => {
    assert.equal(canPlayPagesHere(), false);
  });
  assert.equal(MOBILE_SHELL_NOTE, "Open on another device to play");
});

test("browsers and the Mac app still play pages", () => {
  withWindow({}, () => assert.equal(canPlayPagesHere(), true));
  withWindow({ __markhorShell: { mac: true } }, () => assert.equal(canPlayPagesHere(), true));
  withWindow({ __markhorShell: { mobile: "yes" } }, () => assert.equal(canPlayPagesHere(), true));
  withWindow(undefined, () => assert.equal(canPlayPagesHere(), true));
});

test("Safari and other browsers are told typed text can leak", () => {
  assert.equal(pageLeakNote(SAFARI, false), SAFARI_NOTE);
  assert.equal(pageLeakNote(IPHONE_SAFARI, false), SAFARI_NOTE);
  assert.equal(pageLeakNote(IPHONE_CHROME, false), BROWSER_NOTE);
  assert.equal(pageLeakNote(FIREFOX, false), BROWSER_NOTE);
  assert.equal(SAFARI_NOTE, "Safari can leak what you type into this page");
});

test("Chromium and the Mac app show no leak note", () => {
  assert.equal(pageLeakNote(CHROME, false), null);
  assert.equal(pageLeakNote(MAC_APP, true), null);
  assert.equal(pageLeakNote(SAFARI, true), null);
});
