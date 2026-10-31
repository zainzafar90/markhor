import assert from "node:assert/strict";
import { test } from "node:test";

import { cardDecision, peekAction, type DeckKey } from "../state/deck-key-model.ts";
import * as wall from "../wall/deck-wall-model.ts";

function key(letter: string, over: Partial<DeckKey> = {}): DeckKey {
  return {
    key: letter,
    defaultPrevented: false,
    repeat: false,
    isComposing: false,
    ctrlKey: false,
    altKey: false,
    metaKey: false,
    shiftKey: false,
    ...over,
  };
}

test("focused card Y and N use the button decisions, ignoring typing and busy keys", () => {
  assert.equal(cardDecision(key("y"), { focused: false, typing: false, busy: false }), null);
  assert.equal(cardDecision(key("Y"), { focused: true, typing: false, busy: false }), "allow");
  assert.equal(cardDecision(key("n"), { focused: true, typing: false, busy: false }), "deny");
  assert.equal(cardDecision(key("x"), { focused: true, typing: false, busy: false }), null);
  assert.equal(cardDecision(key("y"), { focused: true, typing: true, busy: false }), null);
  assert.equal(cardDecision(key("y"), { focused: true, typing: false, busy: true }), null);

  for (const over of [
    { repeat: true },
    { isComposing: true },
    { ctrlKey: true },
    { metaKey: true },
    { altKey: true },
    { shiftKey: true },
    { defaultPrevented: true },
  ]) {
    assert.equal(cardDecision(key("y", over), { focused: true, typing: false, busy: false }), null);
  }
});

test("peek modifier keys require focus in the peek or its own card and the exact platform modifier", () => {
  for (const mac of [true, false]) {
    const modifier = mac ? { metaKey: true } : { ctrlKey: true };
    const other = mac ? { ctrlKey: true } : { metaKey: true };

    for (const [letter, action] of [
      ["e", "shelve"],
      ["o", "open"],
      ["\\", "beside"],
    ]) {
      const event = key(letter!, modifier);

      assert.equal(peekAction(event, mac, { peek: false, card: false, typing: true }), null);
      assert.equal(peekAction(event, mac, { peek: true, card: false, typing: true }), action);
      assert.equal(peekAction(event, mac, { peek: false, card: true, typing: false }), action);
      assert.equal(
        peekAction(key(letter!, other), mac, { peek: true, card: false, typing: false }),
        null,
      );

      for (const over of [
        { metaKey: true, ctrlKey: true },
        { ...modifier, altKey: true },
        { ...modifier, shiftKey: true },
        { ...modifier, repeat: true },
        { ...modifier, isComposing: true },
        { ...modifier, defaultPrevented: true },
      ]) {
        assert.equal(
          peekAction(key(letter!, over), mac, { peek: true, card: false, typing: false }),
          null,
        );
      }
    }
  }
});

test("plain peek keys stay inside their focus scope and ignore editors", () => {
  const inside = { peek: true, card: false, typing: false };

  assert.equal(peekAction(key("Y"), true, inside), "yes");
  assert.equal(peekAction(key("n"), true, inside), "no");
  assert.equal(peekAction(key("y"), true, { ...inside, typing: true }), null);
  assert.equal(peekAction(key("y"), true, { peek: false, card: true, typing: false }), null);
  assert.equal(peekAction(key("Escape"), true, inside), "close");
  assert.equal(peekAction(key("Escape"), true, { peek: false, card: false, typing: true }), null);
});

test("Wall Enter replies only from the tile and leaves buttons and handled keys alone", () => {
  assert.equal(typeof wall.wallAction, "function");

  const tile = { tile: true, typing: false };

  assert.equal(wall.wallAction(key("Enter"), tile), "reply");
  assert.equal(wall.wallAction(key("Enter"), { tile: false, typing: false }), null);
  assert.equal(wall.wallAction(key("Enter"), { tile: false, typing: true }), null);
  assert.equal(wall.wallAction(key("Enter", { defaultPrevented: true }), tile), null);
  assert.equal(wall.wallAction(key("Escape", { defaultPrevented: true }), tile), null);
  assert.equal(wall.wallAction(key("Enter", { isComposing: true }), tile), null);
  assert.equal(wall.wallAction(key("ArrowRight"), tile), "ArrowRight");
  assert.equal(wall.wallAction(key("ArrowRight"), { tile: false, typing: true }), null);
  assert.equal(wall.wallAction(key("o", { metaKey: true }), tile), "open");
  assert.equal(wall.wallAction(key("Escape"), tile), "close");
});
