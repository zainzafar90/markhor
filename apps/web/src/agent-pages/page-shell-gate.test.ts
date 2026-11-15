import assert from "node:assert/strict";
import { test } from "node:test";

import { MOBILE_SHELL_NOTE, canPlayPagesHere } from "./page-shell-gate.ts";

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
