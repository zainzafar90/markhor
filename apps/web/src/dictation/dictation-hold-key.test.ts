import assert from "node:assert/strict";
import { test } from "node:test";

import { parseCombo, type Combo } from "../shortcuts/shortcut-combo.ts";
import { holdKeyAction, type HoldKeyEvent } from "./dictation-hold-key.ts";

function combo(text: string): Combo {
  const parsed = parseCombo(text, "mac");

  assert.ok(parsed.ok);
  return parsed.combo;
}

function event(init: Partial<HoldKeyEvent> & { key: string; code: string }): HoldKeyEvent {
  return {
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    repeat: false,
    ...init,
  };
}

const HOLD = combo("Mod+Shift+Space");
const DOWN = event({ key: " ", code: "Space", metaKey: true, shiftKey: true });

test("the bound keys going down start the take", () => {
  assert.equal(holdKeyAction("keydown", DOWN, HOLD), "press");
});

test("the held key repeating is swallowed and does not restart the take", () => {
  assert.equal(holdKeyAction("keydown", { ...DOWN, repeat: true }, HOLD), "repeat");
});

test("a different combo does nothing", () => {
  const other = event({ key: "k", code: "KeyK", metaKey: true });

  assert.equal(holdKeyAction("keydown", other, HOLD), "none");
});

test("lifting the main key ends the hold", () => {
  const up = event({ key: " ", code: "Space", metaKey: true, shiftKey: true });

  assert.equal(holdKeyAction("keyup", up, HOLD), "release");
});

test("lifting Command ends the hold, because a Mac sends no keyup for the main key then", () => {
  const up = event({ key: "Meta", code: "MetaLeft", shiftKey: true });

  assert.equal(holdKeyAction("keyup", up, HOLD), "release");
});

test("lifting a modifier the combo does not use leaves the hold alone", () => {
  const up = event({ key: "Alt", code: "AltLeft", metaKey: true, shiftKey: true });

  assert.equal(holdKeyAction("keyup", up, HOLD), "none");
});

test("an unrelated key coming up leaves the hold alone", () => {
  const up = event({ key: "a", code: "KeyA", metaKey: true, shiftKey: true });

  assert.equal(holdKeyAction("keyup", up, HOLD), "none");
});

test("an F-key binding holds on its own", () => {
  const f13 = combo("F13");

  assert.equal(holdKeyAction("keydown", event({ key: "F13", code: "F13" }), f13), "press");
  assert.equal(holdKeyAction("keyup", event({ key: "F13", code: "F13" }), f13), "release");
});
