import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "./shortcut-actions.ts";
import { parseCombo, type Combo } from "./shortcut-combo.ts";
import { rebound } from "./shortcut-fixture.ts";
import { findAction, matchesAction, matchesCombo, type MatchEvent } from "./shortcut-match.ts";

const NONE = { ctrlKey: false, metaKey: false, altKey: false, shiftKey: false };

function event(patch: Partial<MatchEvent> & { key: string }): MatchEvent {
  return { ...NONE, ...patch };
}

function combo(text: string): Combo {
  const parsed = parseCombo(text, "mac");

  assert.ok(parsed.ok, text);
  return parsed.combo;
}

test("a letter binding matches the letter in either case", () => {
  assert.ok(matchesCombo(event({ key: "k", metaKey: true }), combo("Mod+K")));
  assert.ok(matchesCombo(event({ key: "K", metaKey: true }), combo("Mod+K")));
});

test("an extra modifier on the event does not match, so Cmd+Shift+F is not Cmd+F", () => {
  const shifted = event({ key: "f", metaKey: true, shiftKey: true });
  const alted = event({ key: "f", metaKey: true, altKey: true });

  assert.equal(matchesCombo(shifted, combo("Mod+F")), false);
  assert.equal(matchesCombo(alted, combo("Mod+F")), false);
});

test("a missing modifier does not match, so plain k is not Cmd+K", () => {
  assert.equal(matchesCombo(event({ key: "k" }), combo("Mod+K")), false);
});

test("an unassigned action matches nothing", () => {
  assert.equal(matchesCombo(event({ key: "k", metaKey: true }), null), false);
});

test("digits are read by physical key so shift or a non-us layout does not change them", () => {
  const shifted = event({ key: "!", code: "Digit1", metaKey: true, shiftKey: true });
  const layout = event({ key: "&", code: "Digit1", metaKey: true });

  assert.ok(matchesCombo(shifted, combo("Mod+Shift+1")));
  assert.ok(matchesCombo(layout, combo("Mod+1")));
});

test("keys pressed while an input method composes never match", () => {
  const composing = event({ key: "k", metaKey: true, isComposing: true });

  assert.equal(matchesCombo(composing, combo("Mod+K")), false);
});

/* browser key fields are prototype getters, not own */
class BrowserKeyEvent {
  get key(): string {
    return "k";
  }

  get code(): string {
    return "KeyK";
  }

  get metaKey(): boolean {
    return true;
  }

  get ctrlKey(): boolean {
    return false;
  }

  get altKey(): boolean {
    return false;
  }

  get shiftKey(): boolean {
    return false;
  }

  get isComposing(): boolean {
    return false;
  }
}

test("an event whose fields are prototype getters, like a real keydown, still matches", () => {
  assert.ok(matchesCombo(new BrowserKeyEvent(), combo("Mod+K")));
  assert.equal(findAction(new BrowserKeyEvent(), defaultBindings("mac")), "palette.open");
});

test("a keydown with no key, as browser autofill sends, matches nothing and does not throw", () => {
  const autofill = event({ key: "k", metaKey: true });

  Reflect.deleteProperty(autofill, "key");

  assert.equal(matchesCombo(autofill, combo("Mod+K")), false);
  assert.equal(findAction(autofill, defaultBindings("mac")), null);
});

test("a bare modifier keydown matches nothing", () => {
  assert.equal(matchesCombo(event({ key: "Meta", metaKey: true }), combo("Mod+K")), false);
});

test("the numpad enter key matches an Enter binding", () => {
  const numpad = event({ key: "Enter", code: "NumpadEnter", metaKey: true });

  assert.ok(matchesCombo(numpad, combo("Mod+Enter")));
});

test("an action matches through the bindings it is looked up in", () => {
  const bindings = defaultBindings("mac");

  assert.ok(matchesAction(event({ key: "k", metaKey: true }), "palette.open", bindings));
  assert.equal(matchesAction(event({ key: "k", ctrlKey: true }), "palette.open", bindings), false);
});

test("findAction answers with the one action whose binding the event is", () => {
  const bindings = defaultBindings("other");
  const project = event({ key: "f", ctrlKey: true, shiftKey: true });

  assert.equal(findAction(project, bindings), "search.project");
  assert.equal(findAction(event({ key: "f", ctrlKey: true }), bindings), "find.chat");
  assert.equal(findAction(event({ key: "x", ctrlKey: true }), bindings), null);
});

test("findAction skips an unassigned action and finds the others", () => {
  const bindings = new Map([...defaultBindings("mac"), ["find.chat" as const, null]]);

  assert.equal(findAction(event({ key: "f", metaKey: true }), bindings), null);
  assert.equal(findAction(event({ key: "k", metaKey: true }), bindings), "palette.open");
});

test("an IME composition key never matches, even through its physical code", () => {
  const composing = event({ key: "Process", code: "KeyN", metaKey: true, keyCode: 229 });

  assert.equal(matchesCombo(composing, combo("Mod+N")), false);
});

test("AltGr typing a character never matches a Ctrl+Alt binding", () => {
  const altGr = event({
    key: "@",
    code: "KeyQ",
    ctrlKey: true,
    altKey: true,
    getModifierState: (name) => name === "AltGraph",
  });

  assert.equal(matchesCombo(altGr, combo("Ctrl+Alt+Q")), false);
});

test("ctrl enter and cmd enter both flip on a mac, only ctrl elsewhere", () => {
  const ctrl = event({ key: "Enter", ctrlKey: true });
  const cmd = event({ key: "Enter", metaKey: true });

  assert.ok(matchesAction(ctrl, "composer.flip", defaultBindings("mac")));
  assert.ok(matchesAction(cmd, "composer.flip", defaultBindings("mac")));
  assert.ok(matchesAction(ctrl, "composer.flip", defaultBindings("other")));
  assert.equal(matchesAction(cmd, "composer.flip", defaultBindings("other")), false);
});

test("a rebound flip drops the second combo", () => {
  const moved = rebound("mac", "composer.flip", "Mod+Shift+Enter");

  assert.equal(
    matchesAction(event({ key: "Enter", ctrlKey: true }), "composer.flip", moved),
    false,
  );
});
