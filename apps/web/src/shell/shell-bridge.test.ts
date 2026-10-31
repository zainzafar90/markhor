import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { inDesktopApp, inMacApp } from "./shell-bridge.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

test("only a page with the app's bridge is in the desktop app", () => {
  Reflect.set(globalThis, "window", {});
  assert.equal(inDesktopApp(), false);

  Reflect.set(globalThis, "window", { __markhorShell: {} });
  assert.equal(inDesktopApp(), true);
});

test("only the Mac app's bridge says it is the Mac app", () => {
  Reflect.set(globalThis, "window", { __markhorShell: {} });
  assert.equal(inMacApp(), false);

  Reflect.set(globalThis, "window", { __markhorShell: { mac: true } });
  assert.equal(inMacApp(), true);

  Reflect.set(globalThis, "window", {});
  assert.equal(inMacApp(), false);
});
