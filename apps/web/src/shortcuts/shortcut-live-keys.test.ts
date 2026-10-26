import assert from "node:assert/strict";
import { test } from "node:test";

import { readChatShortcut } from "../conversations/chat-shortcuts.ts";
import { composerChords, keyIntent } from "../composer/composer-keys.ts";
import { isFindKey } from "../find/find-keys.ts";
import { isPaletteKey } from "../palette/use-palette-hotkey.ts";
import { isProjectSearchKey } from "../project-search/project-search-keys.ts";
import { defaultBindings, type ActionId } from "./shortcut-actions.ts";
import type { Combo, KeyEventLike, Platform } from "./shortcut-combo.ts";

/* the registry's defaults must stay what the hard-coded handlers answer to */
const KEY_NAMES: Record<string, string> = { Space: " " };

function codeOf(key: string): string {
  if (/^[1-9]$/.test(key)) {
    return `Digit${key}`;
  }

  return /^[A-Z]$/.test(key) ? `Key${key}` : key;
}

function eventFor(combo: Combo): KeyEventLike {
  const letter = /^[A-Z]$/.test(combo.key);

  return {
    key: letter ? combo.key.toLowerCase() : (KEY_NAMES[combo.key] ?? combo.key),
    code: codeOf(combo.key),
    ctrlKey: combo.ctrl,
    metaKey: combo.meta,
    altKey: combo.alt,
    shiftKey: combo.shift,
  };
}

function press(id: ActionId, platform: Platform): KeyEventLike {
  const combo = defaultBindings(platform).get(id);

  assert.ok(combo, `${id} has no default on ${platform}`);
  return eventFor(combo);
}

const PLATFORMS: readonly Platform[] = ["mac", "other"];

test("the palette default is the key the palette answers to", () => {
  for (const platform of PLATFORMS) {
    assert.ok(isPaletteKey(press("palette.open", platform), defaultBindings(platform)), platform);
  }
});

test("the find default is the key find answers to", () => {
  for (const platform of PLATFORMS) {
    assert.ok(isFindKey(press("find.chat", platform), defaultBindings(platform)), platform);
  }
});

test("the project search default is the key project search answers to", () => {
  for (const platform of PLATFORMS) {
    assert.ok(
      isProjectSearchKey(press("search.project", platform), defaultBindings(platform)),
      platform,
    );
  }
});

test("chat jump, above, below and recent defaults match the chat key reader", () => {
  for (const platform of PLATFORMS) {
    const bindings = defaultBindings(platform);

    assert.deepEqual(readChatShortcut(press("chat.jump.3", platform), bindings), {
      kind: "nth",
      index: 2,
    });
    assert.deepEqual(readChatShortcut(press("chat.above", platform), bindings), {
      kind: "adjacent",
      step: -1,
    });
    assert.deepEqual(readChatShortcut(press("chat.below", platform), bindings), {
      kind: "adjacent",
      step: 1,
    });
    assert.deepEqual(readChatShortcut(press("chat.recent.next", platform), bindings), {
      kind: "recent",
      step: 1,
    });
    assert.deepEqual(readChatShortcut(press("chat.recent.previous", platform), bindings), {
      kind: "recent",
      step: -1,
    });
  }
});

function intentOf(id: ActionId, platform: Platform): string {
  const event = press(id, platform);

  return keyIntent(
    {
      key: event.key,
      shift: event.shiftKey,
      alt: event.altKey,
      ctrl: event.ctrlKey,
      meta: event.metaKey,
      composing: false,
    },
    {
      menuOpen: false,
      menuShown: false,
      canRecall: () => false,
      ...composerChords(defaultBindings(platform)),
    },
  );
}

test("the flip and stash defaults match the composer key reader", () => {
  for (const platform of PLATFORMS) {
    assert.equal(intentOf("composer.flip", platform), "send-other", platform);
    assert.equal(intentOf("composer.stash", platform), "stash", platform);
  }
});

test("the dictation default is none of the composer's own keys", () => {
  for (const platform of PLATFORMS) {
    assert.equal(intentOf("dictation.hold", platform), "none", platform);
  }
});
