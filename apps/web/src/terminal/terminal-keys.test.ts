import assert from "node:assert/strict";
import { test } from "node:test";

import { barKeyText, modifiedText, NO_MODS, toggleMod } from "./terminal-keys.ts";

test("the bar sends Esc, Tab and the punctuation keys as plain text", () => {
  assert.equal(barKeyText("esc", NO_MODS, false), "\x1b");
  assert.equal(barKeyText("tab", NO_MODS, false), "\t");
  assert.equal(barKeyText("|", NO_MODS, false), "|");
  assert.equal(barKeyText("~", NO_MODS, false), "~");
});

test("arrows use the application form when the program asks for it", () => {
  assert.equal(barKeyText("up", NO_MODS, false), "\x1b[A");
  assert.equal(barKeyText("left", NO_MODS, true), "\x1bOD");
});

test("sticky Ctrl turns a letter into its control code", () => {
  assert.equal(modifiedText("c", { ctrl: true, alt: false }), "\x03");
  assert.equal(modifiedText("D", { ctrl: true, alt: false }), "\x04");
});

test("sticky Alt prefixes escape", () => {
  assert.equal(modifiedText("x", { ctrl: false, alt: true }), "\x1bx");
});

test("Ctrl on a character with no control code sends it unchanged", () => {
  assert.equal(modifiedText("1", { ctrl: true, alt: false }), "1");
});

test("a multi-character paste is not modified by sticky keys", () => {
  assert.equal(modifiedText("abc", { ctrl: true, alt: true }), "abc");
});

test("a second tap on a sticky key turns it off again", () => {
  const on = toggleMod(NO_MODS, "ctrl");

  assert.deepEqual(on, { ctrl: true, alt: false });
  assert.deepEqual(toggleMod(on, "ctrl"), NO_MODS);
});

test("Ctrl with a bar arrow adds the modifier code", () => {
  assert.equal(barKeyText("right", { ctrl: true, alt: false }, false), "\x1b[1;5C");
});
