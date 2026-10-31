import assert from "node:assert/strict";
import { test } from "node:test";

import { chat, env, NOW } from "../../conversations/sidebar-groups-fixture.ts";
import { slotKey } from "./deck-model.ts";
import { parseSlots, rememberDeckSlots } from "./deck-slots-store.ts";
import { deckState } from "./deck-state-model.ts";

test("first Deck render saves slots before activity updates or a reorder", () => {
  const saved = new Map<string, string>();
  const original = Object.getOwnPropertyDescriptor(globalThis, "window");

  Object.defineProperty(globalThis, "window", {
    configurable: true,
    value: {
      localStorage: {
        getItem: (key: string) => saved.get(key) ?? null,
        setItem: (key: string, value: string) => saved.set(key, value),
      },
    },
  });

  try {
    const first = {
      ...chat("first", null, new Date(NOW).toISOString()),
      status: "running" as const,
    };
    const second = {
      ...first,
      conversation_id: "second",
      last_activity_at: new Date(NOW - 1_000).toISOString(),
    };
    const index = { envs: [env({ chats: [first, second] })] };
    const initial = deckState(index, [], NOW, new Map(), true);

    assert.ok(initial);
    rememberDeckSlots(initial.deck.cards.map(slotKey));
    assert.deepEqual(JSON.parse(saved.get("markhor.deck-slots") ?? "[]"), [
      "vps:first",
      "vps:second",
    ]);

    index.envs = [
      env({
        chats: [
          {
            ...second,
            last_activity_at: new Date(NOW + 1_000).toISOString(),
            marks: { ...second.marks, pinned: true },
          },
          first,
        ],
      }),
    ];
    const updated = deckState(
      index,
      parseSlots(saved.get("markhor.deck-slots") ?? null),
      NOW,
      initial.waits,
      true,
    );

    assert.deepEqual(updated?.chatIds, initial.chatIds);
    assert.equal(updated?.waits, initial.waits);
    assert.equal(deckState(index, [], NOW, initial.waits, false), null);
  } finally {
    if (original) {
      Object.defineProperty(globalThis, "window", original);
    } else {
      Reflect.deleteProperty(globalThis, "window");
    }
  }
});
