import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { buildDeck, slotKey } from "./deck-model.ts";

const NOW = Date.parse("2026-10-29T12:00:00Z");
const MINUTE = 60_000;

function ago(minutes: number): string {
  return new Date(NOW - minutes * MINUTE).toISOString();
}

function row(id: string, over: Partial<ChatRow> = {}): ChatRow {
  return {
    id,
    title: id,
    status: "running",
    attention: null,
    lastActivityAt: ago(5),
    known: true,
    unread: false,
    envKey: "mac",
    projectId: "p1",
    projectName: "zenro",
    worktree: null,
    branch: null,
    pr: null,
    harness: "claude",
    pinned: false,
    snoozed: false,
    ...over,
  };
}

function ids(rows: readonly ChatRow[]): string[] {
  return rows.map((item) => item.id);
}

test("snoozed and unknown chats go to the shelf", () => {
  const deck = buildDeck(
    [row("a"), row("b", { snoozed: true }), row("c", { known: false })],
    [],
    NOW,
  );

  assert.deepEqual(ids(deck.cards), ["a"]);
  assert.deepEqual(ids(deck.shelf), ["b"]);
});

test("a read idle chat quiet for over two hours leaves unless pinned", () => {
  const quiet = { status: "idle", lastActivityAt: ago(121) } as const;
  const deck = buildDeck([row("a", quiet), row("b", { ...quiet, pinned: true })], [], NOW);

  assert.deepEqual(ids(deck.cards), ["b"]);
  assert.deepEqual(ids(deck.shelf), ["a"]);
});

test("an unread chat stays however quiet it is", () => {
  const deck = buildDeck(
    [row("a", { status: "idle", unread: true, lastActivityAt: ago(130) })],
    [],
    NOW,
  );

  assert.deepEqual(ids(deck.cards), ["a"]);
});

test("pinned first, then saved slots, then newest; status never reorders", () => {
  const rows = [
    row("new", { lastActivityAt: ago(1) }),
    row("b", { status: "needs_attention", attention: "approval" }),
    row("a"),
    row("pin", { pinned: true, lastActivityAt: ago(50) }),
  ];
  const deck = buildDeck(rows, [slotKey(rows[2]!), slotKey(rows[1]!)], NOW);

  assert.deepEqual(ids(deck.cards), ["pin", "a", "b", "new"]);
});

test("a full deck shelves the oldest read card to make room", () => {
  const rows = [
    row("old", { status: "idle", lastActivityAt: ago(100) }),
    row("older", { status: "idle", lastActivityAt: ago(110) }),
    row("work"),
    row("ask", { status: "needs_attention", attention: "question" }),
  ];
  const deck = buildDeck(rows, [], NOW, 3);

  assert.deepEqual(ids(deck.shelf), ["older"]);
  assert.equal(deck.cards.length, 3);
});

test("pinned and needs-you cards are the last to leave a full deck", () => {
  const rows = [
    row("pin", { pinned: true }),
    row("ask", { status: "needs_attention", attention: "approval" }),
    row("work"),
  ];
  const deck = buildDeck(rows, [], NOW, 2);

  assert.deepEqual(ids(deck.shelf), ["work"]);
});
