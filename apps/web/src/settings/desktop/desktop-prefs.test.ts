import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { desktopPrefsPart, problemText, withPatch } from "./desktop-prefs.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

test("the part exists only when the app injects read and write", () => {
  Reflect.set(globalThis, "window", {});
  assert.equal(desktopPrefsPart(), null);

  Reflect.set(globalThis, "window", { __markhorShell: { desktopPrefs: { read() {} } } });
  assert.equal(desktopPrefsPart(), null);

  Reflect.set(globalThis, "window", {
    __markhorShell: { desktopPrefs: { read() {}, write() {} } },
  });
  assert.notEqual(desktopPrefsPart(), null);
});

test("a patch changes only the named field", () => {
  const before = { global_shortcut: null, confirm_quit: true, quit_twice: false, spellcheck: true };

  assert.deepEqual(withPatch(before, { spellcheck: false }), { ...before, spellcheck: false });
});

test("a refusal shows Rust's words, else a plain fallback", () => {
  assert.equal(problemText("Space needs a modifier key"), "Space needs a modifier key");
  assert.equal(problemText(new Error("x")), "The desktop app refused that change.");
});
