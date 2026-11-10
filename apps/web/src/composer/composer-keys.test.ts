import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import {
  composerChords,
  keyIntent,
  type Chords,
  type KeyContext,
  type KeyInput,
} from "./composer-keys.ts";

const press = (key: string, patch: Partial<KeyInput> = {}): KeyInput => ({
  key,
  shift: false,
  alt: false,
  ctrl: false,
  meta: false,
  composing: false,
  ...patch,
});

const MAC = composerChords(defaultBindings("mac"));
const OTHER = composerChords(defaultBindings("other"));

const closed = (recall = true, chords: Chords = MAC): KeyContext => ({
  menuOpen: false,
  menuShown: false,
  canRecall: () => recall,
  ...chords,
});
const open: KeyContext = { menuOpen: true, menuShown: true, canRecall: () => true, ...MAC };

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
  const noted: KeyContext = { menuOpen: false, menuShown: true, canRecall: () => false, ...MAC };

  assert.equal(keyIntent(press("Escape"), noted), "menu-close");
  assert.equal(keyIntent(press("Enter"), noted), "send");
});

test("with the menu closed enter sends and shift enter is a new line", () => {
  assert.equal(keyIntent(press("Enter"), closed()), "send");
  assert.equal(keyIntent(press("Enter", { shift: true }), closed()), "none");
});

test("mod enter does the other of queue and steer, on mac and elsewhere", () => {
  assert.equal(keyIntent(press("Enter", { meta: true }), closed()), "send-other");
  assert.equal(keyIntent(press("Enter", { ctrl: true }), closed(true, OTHER)), "send-other");
  assert.equal(keyIntent(press("Enter", { meta: true, shift: true }), closed()), "none");
});

test("ctrl enter also does the other send on a mac", () => {
  assert.equal(keyIntent(press("Enter", { ctrl: true }), closed()), "send-other");
});

test("modified enter with the menu open picks and never sends", () => {
  for (const modifier of ["meta", "ctrl", "alt"] as const) {
    assert.equal(keyIntent(press("Enter", { [modifier]: true }), open), "menu-pick");
  }

  assert.equal(keyIntent(press("Enter", { shift: true }), open), "none");
});

test("a rebound flip key does the other send and the old key sends as usual", () => {
  const moved = composerChords(rebound("mac", "composer.flip", "Mod+Shift+Enter"));

  assert.equal(
    keyIntent(press("Enter", { meta: true, shift: true }), closed(true, moved)),
    "send-other",
  );
  assert.equal(keyIntent(press("Enter", { meta: true }), closed(true, moved)), "send");
});

test("an unassigned flip key leaves mod enter as a plain send", () => {
  const none = composerChords(rebound("mac", "composer.flip", null));

  assert.equal(keyIntent(press("Enter", { meta: true }), closed(true, none)), "send");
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
  assert.equal(keyIntent(press("S", { ctrl: true }), closed(true, OTHER)), "stash");
  assert.equal(keyIntent(press("s"), closed()), "none");
});

test("a rebound stash key stashes and the old key no longer does", () => {
  const moved = composerChords(rebound("mac", "composer.stash", "Mod+Alt+S"));

  assert.equal(keyIntent(press("s", { meta: true, alt: true }), closed(true, moved)), "stash");
  assert.equal(keyIntent(press("s", { meta: true }), closed(true, moved)), "none");
});

test("a stash key sent with its physical code still stashes", () => {
  assert.equal(keyIntent(press("s", { meta: true, code: "KeyS" }), closed()), "stash");
});

test("the same bindings object gives the same chords, a new one gives its own", () => {
  const bindings = defaultBindings("mac");

  assert.equal(composerChords(bindings), composerChords(bindings));
  assert.notEqual(composerChords(defaultBindings("mac")), composerChords(bindings));
});

test("escape stops a running turn only when no menu is shown and keys are plain", () => {
  const running: KeyContext = { ...closed(), running: true };
  const shown: KeyContext = { ...open, running: true };

  assert.equal(keyIntent(press("Escape"), running), "stop");
  assert.equal(keyIntent(press("Escape"), closed()), "none");
  assert.equal(keyIntent(press("Escape", { shift: true }), running), "none");
  assert.equal(keyIntent(press("Escape"), shown), "menu-close");
  assert.equal(keyIntent(press("Escape", { composing: true }), running), "ime");
});

const withKey = (chords: Chords): KeyContext => ({ ...closed(true, chords), sendKey: "mod-enter" });

test("with mod enter chosen, mod enter is a plain send even if flip is rebound", () => {
  const moved = composerChords(rebound("mac", "composer.flip", "Mod+Alt+Enter"));
  const none = composerChords(rebound("mac", "composer.flip", null));

  assert.equal(keyIntent(press("Enter", { meta: true }), withKey(MAC)), "send");
  assert.equal(keyIntent(press("Enter", { meta: true }), withKey(moved)), "send");
  assert.equal(keyIntent(press("Enter", { meta: true }), withKey(none)), "send");
});
