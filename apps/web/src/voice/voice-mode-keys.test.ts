import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { composerChords, keyIntent } from "../composer/composer-keys.ts";
import { checkCollision } from "../shortcuts/shortcut-collision.ts";
import { parseCombo, type Combo } from "../shortcuts/shortcut-combo.ts";
import { isEndKey, voiceShortcutAction, type VoiceKeyEvent } from "./voice-mode-keys.ts";

function combo(text: string): Combo {
  const parsed = parseCombo(text, "mac");

  assert.ok(parsed.ok);

  return parsed.combo;
}

function event(init: Partial<VoiceKeyEvent> & { key: string; code: string }): VoiceKeyEvent {
  return {
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    repeat: false,
    isComposing: false,
    ...init,
  };
}

const BOUND = combo("Mod+Shift+U");
const DOWN = event({ key: "u", code: "KeyU", metaKey: true, shiftKey: true });

test("the bound keys going down press the voice shortcut", () => {
  assert.equal(voiceShortcutAction(DOWN, BOUND), "press");
});

test("a held key repeating is swallowed and does not press again", () => {
  assert.equal(voiceShortcutAction({ ...DOWN, repeat: true }, BOUND), "swallow");
});

test("other keys, and no binding at all, do nothing", () => {
  assert.equal(
    voiceShortcutAction(event({ key: "u", code: "KeyU", metaKey: true }), BOUND),
    "none",
  );
  assert.equal(voiceShortcutAction(DOWN, null), "none");
});

test("keys pressed while an input method is composing never press it", () => {
  assert.equal(voiceShortcutAction({ ...DOWN, isComposing: true }, BOUND), "none");
});

test("the default voice shortcut is none of the composer's own send keys", () => {
  for (const platform of ["mac", "other"] as const) {
    const bindings = defaultBindings(platform);
    const bound = bindings.get("voice.mode");

    assert.ok(bound, platform);

    const intent = keyIntent(
      {
        key: bound.key.toLowerCase(),
        shift: bound.shift,
        alt: bound.alt,
        ctrl: bound.ctrl,
        meta: bound.meta,
        composing: false,
      },
      {
        menuOpen: false,
        menuShown: false,
        canRecall: () => false,
        ...composerChords(bindings),
      },
    );

    assert.equal(intent, "none", platform);
  }
});

test("Escape ends voice mode, but not inside a terminal or while composing", () => {
  const escape = event({ key: "Escape", code: "Escape" });

  assert.equal(isEndKey(escape, false), true);
  assert.equal(isEndKey(escape, true), false);
  assert.equal(isEndKey({ ...escape, isComposing: true }, false), false);
  assert.equal(isEndKey(event({ key: "a", code: "KeyA" }), false), false);
});

test("the default voice shortcut collides with no other shortcut and no reserved key", () => {
  for (const platform of ["mac", "other"] as const) {
    const bindings = defaultBindings(platform);
    const bound = bindings.get("voice.mode");

    assert.ok(bound, platform);
    assert.deepEqual(
      checkCollision(bound, "voice.mode", bindings, { platform, desktopApp: false }),
      { kind: "free" },
      platform,
    );
  }
});
