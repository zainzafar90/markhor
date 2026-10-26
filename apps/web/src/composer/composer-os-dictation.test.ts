import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { composerChords, keyIntent, type KeyContext, type KeyInput } from "./composer-keys.ts";
import { findTrigger } from "./trigger/composer-trigger.ts";

/* macOS Dictation and phone keyboards compose text like an IME does */
const COMPOSING: Omit<KeyInput, "key"> = {
  shift: false,
  alt: false,
  ctrl: false,
  meta: false,
  composing: true,
};

function context(asked: string[]): KeyContext {
  return {
    menuOpen: false,
    menuShown: false,
    canRecall(direction) {
      asked.push(direction);
      return true;
    },
    ...composerChords(defaultBindings("mac")),
  };
}

test("send does not fire while dictated text is being composed", () => {
  assert.equal(keyIntent({ ...COMPOSING, key: "Enter" }, context([])), "ime");
  assert.equal(keyIntent({ ...COMPOSING, key: "Enter", meta: true }, context([])), "ime");
});

test("history recall does not fire, and does not even measure the caret, while composing", () => {
  const asked: string[] = [];

  assert.equal(keyIntent({ ...COMPOSING, key: "ArrowUp" }, context(asked)), "ime");
  assert.equal(keyIntent({ ...COMPOSING, key: "ArrowDown" }, context(asked)), "ime");
  assert.deepEqual(asked, []);
});

test("a dictated slash or at sign opens no menu until the text is committed", () => {
  assert.equal(findTrigger("/", 1, true), null);
  assert.equal(findTrigger("look at @", 9, true), null);
});
