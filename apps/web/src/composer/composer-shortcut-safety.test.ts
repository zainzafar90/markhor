import assert from "node:assert/strict";
import { test } from "node:test";

import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { matchesAction } from "../shortcuts/shortcut-match.ts";
import { composerChords, keyIntent, type KeyInput } from "./composer-keys.ts";

function input(modifier: "alt" | "ctrl"): KeyInput {
  return {
    key: "Enter",
    code: "Enter",
    shift: false,
    alt: modifier === "alt",
    ctrl: modifier === "ctrl",
    meta: false,
    composing: false,
  };
}

function intent(key: KeyInput, action: "dictation.hold" | "chat.new", combo: string): string {
  const bindings = rebound("mac", action, combo);

  return keyIntent(key, {
    menuOpen: false,
    menuShown: false,
    canRecall: () => false,
    ...composerChords(bindings),
  });
}

test("a permitted dictation shortcut does not also send the composer draft", () => {
  const cases: ["alt" | "ctrl", string][] = [
    ["alt", "Alt+Enter"],
    ["ctrl", "Ctrl+Enter"],
  ];

  for (const [modifier, combo] of cases) {
    assert.equal(intent(input(modifier), "dictation.hold", combo), "none", combo);
  }
});

test("a rebound new-chat shortcut does not also send the composer draft", () => {
  const key = input("alt");
  const bindings = rebound("mac", "chat.new", "Alt+Enter");

  assert.equal(
    matchesAction(
      {
        key: key.key,
        code: key.code,
        shiftKey: key.shift,
        altKey: key.alt,
        ctrlKey: key.ctrl,
        metaKey: key.meta,
      },
      "chat.new",
      bindings,
    ),
    true,
  );
  assert.equal(intent(key, "chat.new", "Alt+Enter"), "none");
});

test("a key consumed earlier is not sent by the composer", () => {
  const key: KeyInput & { defaultPrevented: boolean } = {
    ...input("alt"),
    defaultPrevented: true,
  };

  assert.equal(intent(key, "dictation.hold", "Mod+Shift+Space"), "none");
});
