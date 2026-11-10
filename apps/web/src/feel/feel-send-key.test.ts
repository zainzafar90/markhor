import assert from "node:assert/strict";
import { test } from "node:test";

import { composerChords, keyIntent, type KeyInput } from "../composer/composer-keys.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { secondSlot } from "../shortcuts/shortcut-actions.ts";
import { sendKeySetting, type SendKey } from "./feel-send-key.ts";

const ENTER: KeyInput = {
  key: "Enter",
  code: "Enter",
  shift: false,
  alt: false,
  ctrl: false,
  meta: false,
  composing: false,
};

function intent(key: KeyInput, sendKey: SendKey | undefined): string {
  return keyIntent(key, {
    menuOpen: false,
    menuShown: false,
    canRecall: () => false,
    sendKey,
    ...composerChords(rebound("mac", "chat.new", "Mod+N")),
  });
}

test("Enter sends by default and when chosen", () => {
  assert.equal(intent(ENTER, undefined), "send");
  assert.equal(intent(ENTER, "enter"), "send");
});

test("with mod-enter, plain Enter is a newline and Shift+Enter stays one", () => {
  assert.equal(intent(ENTER, "mod-enter"), "none");
  assert.equal(intent({ ...ENTER, shift: true }, "mod-enter"), "none");
});

test("with mod-enter, Cmd+Enter and Ctrl+Enter still send", () => {
  assert.equal(intent({ ...ENTER, meta: true }, "mod-enter"), "send-other");
  assert.equal(intent({ ...ENTER, ctrl: true }, "mod-enter"), "send-other");
});

test("with mod-enter and no flip chord, Cmd or Ctrl+Enter sends", () => {
  const unbound = new Map(rebound("mac", "composer.flip", null));

  unbound.set(secondSlot("composer.flip"), null);

  const bare = (key: KeyInput): string =>
    keyIntent(key, {
      menuOpen: false,
      menuShown: false,
      canRecall: () => false,
      sendKey: "mod-enter",
      ...composerChords(unbound),
    });

  assert.equal(bare({ ...ENTER, meta: true }), "send");
  assert.equal(bare({ ...ENTER, ctrl: true }), "send");
  assert.equal(bare(ENTER), "none");
});

test("with mod-enter, Mod+Shift+Enter is the default send beside the flip", () => {
  assert.equal(intent({ ...ENTER, meta: true, shift: true }, "mod-enter"), "send");
  assert.equal(intent({ ...ENTER, ctrl: true, shift: true }, "mod-enter"), "send");
  assert.equal(intent({ ...ENTER, meta: true, shift: true }, "enter"), "none");
});

test("mod-enter never takes an open menu's Enter", () => {
  const picked = keyIntent(ENTER, {
    menuOpen: true,
    menuShown: true,
    canRecall: () => false,
    sendKey: "mod-enter",
    ...composerChords(rebound("mac", "chat.new", "Mod+N")),
  });

  assert.equal(picked, "menu-pick");
});

test("send key reads known values only", () => {
  assert.equal(sendKeySetting.parse("mod-enter"), "mod-enter");
  assert.equal(sendKeySetting.parse("cmd"), "enter");
});
