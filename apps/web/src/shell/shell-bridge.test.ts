import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { inDesktopApp } from "./shell-bridge.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

test("only a page with the app's bridge is in the desktop app", () => {
  Reflect.set(globalThis, "window", {});
  assert.equal(inDesktopApp(), false);

  Reflect.set(globalThis, "window", { __markhorShell: {} });
  assert.equal(inDesktopApp(), true);
});

test("an older desktop app's bridge name still counts", () => {
  Reflect.set(globalThis, "window", { __zenroShell: {} });
  assert.equal(inDesktopApp(), true);
});
