import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { buildDeck } from "../state/deck-model.ts";

const NOW = Date.parse("2026-10-29T12:00:00Z");

function row(id: string, over: Partial<ChatRow> = {}): ChatRow {
  return {
    id,
    title: id,
    status: "idle",
    attention: null,
    lastActivityAt: new Date(NOW - 60_000).toISOString(),
    known: true,
    unread: false,
    envKey: "mac",
    projectId: "p1",
    projectName: "markhor",
    worktree: null,
    branch: null,
    pr: null,
    harness: "claude",
    pinned: false,
    snoozed: false,
    ...over,
  };
}

test("one fresh chat leaves the shelf empty, so every count reads 0", () => {
  const deck = buildDeck([row("a")], [], NOW);

  assert.equal(deck.cards.length, 1);
  assert.equal(deck.shelf.length, 0);
});

test("the shelf counts only known chats the deck left out", () => {
  const rows = [row("a"), row("b", { snoozed: true }), row("c", { known: false })];
  const deck = buildDeck(rows, [], NOW);

  assert.deepEqual(
    deck.shelf.map((chat) => chat.id),
    ["b"],
  );
});
