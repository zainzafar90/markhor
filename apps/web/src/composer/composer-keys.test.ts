import assert from "node:assert/strict";
import { test } from "node:test";

import { keyIntent, type KeyContext, type KeyInput } from "./composer-keys.ts";

const press = (key: string, patch: Partial<KeyInput> = {}): KeyInput => ({
  key,
  shift: false,
  alt: false,
  ctrl: false,
  meta: false,
  composing: false,
  ...patch,
});

const closed = (recall = true): KeyContext => ({
  menuOpen: false,
  menuShown: false,
  canRecall: () => recall,
});
const open: KeyContext = { menuOpen: true, menuShown: true, canRecall: () => true };

test("while an ime composes, enter, arrows, tab and escape all go to the ime", () => {
  for (const key of ["Enter", "ArrowUp", "ArrowDown", "Tab", "Escape", "s"]) {
    assert.equal(keyIntent(press(key, { composing: true, meta: key === "s" }), open), "ime");
  }
});

test("enter with the menu open picks and never sends; escape closes", () => {
  assert.equal(keyIntent(press("Enter"), open), "menu-pick");
  assert.equal(keyIntent(press("Tab"), open), "menu-pick");
  assert.equal(keyIntent(press("Escape"), open), "menu-close");
  assert.equal(keyIntent(press("ArrowUp"), open), "menu-prev");
});

test("a menu showing only a note closes on escape but lets enter send", () => {
  const noted: KeyContext = { menuOpen: false, menuShown: true, canRecall: () => false };

  assert.equal(keyIntent(press("Escape"), noted), "menu-close");
  assert.equal(keyIntent(press("Enter"), noted), "send");
});

test("with the menu closed enter sends and shift enter is a new line", () => {
  assert.equal(keyIntent(press("Enter"), closed()), "send");
  assert.equal(keyIntent(press("Enter", { shift: true }), closed()), "none");
});

test("mod enter does the other of queue and steer, on mac and elsewhere", () => {
  assert.equal(keyIntent(press("Enter", { meta: true }), closed()), "send-other");
  assert.equal(keyIntent(press("Enter", { ctrl: true }), closed()), "send-other");
  assert.equal(keyIntent(press("Enter", { meta: true, shift: true }), closed()), "none");
  assert.equal(keyIntent(press("Enter", { meta: true }), open), "send-other");
});

test("arrows recall only when allowed and never with a modifier", () => {
  assert.equal(keyIntent(press("ArrowUp"), closed()), "recall-back");
  assert.equal(keyIntent(press("ArrowDown"), closed()), "recall-forward");
  assert.equal(keyIntent(press("ArrowUp"), closed(false)), "none");

  for (const modifier of ["shift", "alt", "ctrl", "meta"] as const) {
    assert.equal(keyIntent(press("ArrowUp", { [modifier]: true }), closed()), "none");
  }
});

test("mod s stashes on mac and elsewhere", () => {
  assert.equal(keyIntent(press("s", { meta: true }), closed()), "stash");
  assert.equal(keyIntent(press("S", { ctrl: true }), closed()), "stash");
  assert.equal(keyIntent(press("s"), closed()), "none");
});
