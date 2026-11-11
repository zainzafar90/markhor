import assert from "node:assert/strict";
import { test } from "node:test";

import {
  comboFromEvent,
  parseCombo,
  sameCombo,
  serializeCombo,
  type Combo,
  type KeyEventLike,
} from "./shortcut-combo.ts";
import { comboKeys, comboLabel } from "./shortcut-label.ts";

function parsed(text: string, platform: "mac" | "other" = "mac"): Combo {
  const result = parseCombo(text, platform);

  assert.equal(result.ok, true, `${text} should parse`);
  assert.ok(result.ok);
  return result.combo;
}

test("Mod is Command on a Mac and Control elsewhere", () => {
  assert.deepEqual(parsed("Mod+Shift+F", "mac"), {
    meta: true,
    ctrl: false,
    alt: false,
    shift: true,
    key: "F",
  });
  assert.deepEqual(parsed("Mod+Shift+F", "other"), {
    meta: false,
    ctrl: true,
    alt: false,
    shift: true,
    key: "F",
  });
});

test("cmd-s and mod-s are one shortcut, not two stored strings", () => {
  assert.ok(sameCombo(parsed("cmd-s"), parsed("mod+S")));
  assert.ok(sameCombo(parsed("Command+s"), parsed("Mod+S")));
});

test("Control and Mod are the same key off a Mac, different on a Mac", () => {
  assert.ok(sameCombo(parsed("Ctrl+K", "other"), parsed("Mod+K", "other")));
  assert.ok(!sameCombo(parsed("Ctrl+K", "mac"), parsed("Mod+K", "mac")));
});

test("text that names no key or an unknown key is refused with a reason", () => {
  for (const text of ["", "Mod+", "Mod+Shift", "Mod+Wibble", "Mod++K", "Hyper+K"]) {
    const result = parseCombo(text, "mac");

    assert.equal(result.ok, false, `${text} should not parse`);
  }
});

test("a combo saves as platform-neutral text that reads back the same", () => {
  for (const platform of ["mac", "other"] as const) {
    for (const text of ["Mod+Shift+Space", "Ctrl+Tab", "Alt+F4", "Mod+Slash", "F5"]) {
      const combo = parsed(text, platform);

      assert.deepEqual(parsed(serializeCombo(combo, platform), platform), combo);
    }
  }

  assert.equal(serializeCombo(parsed("cmd-shift-f"), "mac"), "Mod+Shift+F");
});

test("labels use Mac symbols on a Mac and words elsewhere", () => {
  assert.equal(comboLabel(parsed("Mod+Shift+Space", "mac"), "mac"), "⇧⌘Space");
  assert.equal(comboLabel(parsed("Mod+Shift+Space", "other"), "other"), "Ctrl+Shift+Space");
});

function press(init: Partial<KeyEventLike> & { key: string; code: string }): KeyEventLike {
  return { ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...init };
}

test("a digit is read by its physical key so a shifted layout cannot change it", () => {
  const combo = comboFromEvent(press({ key: "&", code: "Digit1", metaKey: true }));

  assert.equal(combo?.key, "1");
});

test("a letter is read by what it types, so AZERTY Q stays Q", () => {
  assert.equal(comboFromEvent(press({ key: "q", code: "KeyA", ctrlKey: true }))?.key, "Q");
});

test("a letter on a non-Latin layout falls back to its physical key", () => {
  assert.equal(comboFromEvent(press({ key: "ф", code: "KeyA", ctrlKey: true }))?.key, "A");
});

test("a bare modifier press is no combo yet", () => {
  assert.equal(comboFromEvent(press({ key: "Shift", code: "ShiftLeft", shiftKey: true })), null);
  assert.equal(comboFromEvent(press({ key: "Meta", code: "MetaLeft", metaKey: true })), null);
});

test("punctuation is read by physical key", () => {
  assert.equal(comboFromEvent(press({ key: "?", code: "Slash", ctrlKey: true }))?.key, "Slash");
});

test("comboKeys splits modifiers and key", () => {
  assert.deepEqual(comboKeys(parsed("Mod+Shift+Space", "mac"), "mac"), ["⇧", "⌘", "Space"]);
  assert.deepEqual(comboKeys(parsed("Mod+Shift+Space", "other"), "other"), [
    "Ctrl",
    "Shift",
    "Space",
  ]);
});
