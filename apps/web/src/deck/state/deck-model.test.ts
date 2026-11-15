import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { buildDeck } from "./deck-model.ts";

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

test("a read idle chat quiet for over three days leaves unless pinned", () => {
  const quiet = { status: "idle", lastActivityAt: ago(3 * 24 * 60 + 1) } as const;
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

test("saved slots stay authoritative when activity and pinning change", () => {
  const rows = [
    row("new", { lastActivityAt: ago(1) }),
    row("b", { status: "needs_attention", attention: "approval" }),
    row("a"),
    row("pin", { pinned: true, lastActivityAt: ago(50) }),
  ];
  const slots = ["mac:a", "mac:b", "mac:pin", "mac:new"];
  const deck = buildDeck(rows, slots, NOW);

  assert.notDeepEqual(ids(deck.cards), ["pin", "a", "b", "new"]);
  assert.deepEqual(ids(deck.cards), ["a", "b", "pin", "new"]);
  assert.deepEqual(
    ids(
      buildDeck(
        rows.toReversed().map((item) => ({ ...item, pinned: true })),
        slots,
        NOW,
      ).cards,
    ),
    ["a", "b", "pin", "new"],
  );
});

test("a due shelf return beats the quiet and settled rules", () => {
  const quiet = { status: "idle", lastActivityAt: ago(5_000) } as const;
  const deck = buildDeck(
    [
      row("due", { ...quiet, returnAt: ago(0) }),
      row("future", { ...quiet, returnAt: ago(-1), snoozed: true }),
      row("quiet", quiet),
    ],
    [],
    NOW,
  );

  assert.deepEqual(ids(deck.cards), ["due"]);
  assert.deepEqual(ids(deck.shelf).toSorted(), ["future", "quiet"]);
});

test("a quiet shelf return makes room on a full deck", () => {
  const rows = [
    row("due", { status: "idle", lastActivityAt: ago(5_000), returnAt: ago(0) }),
    row("read", { status: "idle", lastActivityAt: ago(100) }),
    row("work"),
  ];
  const deck = buildDeck(rows, [], NOW, 2);

  assert.deepEqual(ids(deck.cards).toSorted(), ["due", "work"]);
  assert.deepEqual(ids(deck.shelf), ["read"]);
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

test("an agent's helper chat stays off the deck until it needs you", () => {
  const deck = buildDeck(
    [
      row("parent"),
      row("helper", { startedBy: "parent" }),
      row("asking", { startedBy: "parent", status: "needs_attention", attention: "approval" }),
    ],
    [],
    NOW,
  );

  assert.deepEqual(ids(deck.cards).toSorted(), ["asking", "parent"]);
  assert.deepEqual(ids(deck.shelf), ["helper"]);
});
