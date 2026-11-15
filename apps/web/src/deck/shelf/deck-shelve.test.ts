import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import type { ShelveRule } from "../../sidebar/shelve/shelve-rule.ts";
import { buildDeck } from "../state/deck-model.ts";

const NOW = Date.parse("2026-11-15T12:00:00Z");
const DAY = 24 * 60 * 60_000;
const RULE: ShelveRule = { afterMs: 3 * DAY, keepOpenPrs: true, kept: new Set() };

function row(id: string, quietDays: number, over: Partial<ChatRow> = {}): ChatRow {
  return {
    id,
    title: id,
    status: "idle",
    attention: null,
    lastActivityAt: new Date(NOW - quietDays * DAY).toISOString(),
    known: true,
    unread: false,
    envKey: "mac",
    projectId: null,
    projectName: null,
    worktree: null,
    branch: null,
    pr: null,
    harness: "claude",
    pinned: false,
    snoozed: false,
    ...over,
  };
}

const ids = (rows: readonly ChatRow[]): string[] => rows.map((item) => item.id);

test("an old chat with an open PR stays on the deck until that setting is off", () => {
  const rows = [row("pr", 10, { openPr: true }), row("old", 10)];

  assert.deepEqual(ids(buildDeck(rows, [], NOW, 6, RULE).cards), ["pr"]);
  assert.deepEqual(ids(buildDeck(rows, [], NOW, 6, { ...RULE, keepOpenPrs: false }).cards), []);
});

test("a kept chat stays however old, and never turns shelving off", () => {
  const rows = [row("keep", 30), row("old", 30)];
  const rule = { ...RULE, kept: new Set(["mac:keep"]) };
  const never = buildDeck(rows, [], NOW, 6, { ...RULE, afterMs: Infinity });

  assert.deepEqual(ids(buildDeck(rows, [], NOW, 6, rule).cards), ["keep"]);
  assert.deepEqual(ids(never.cards).toSorted(), ["keep", "old"]);
});

test("chats moved only for room are listed as full, not as idle", () => {
  const rows = [row("a", 0.1), row("b", 0.2), row("c", 0.3), row("old", 10)];
  const deck = buildDeck(rows, [], NOW, 2, RULE);

  assert.deepEqual(ids(deck.cards), ["a", "b"]);
  assert.deepEqual(ids(deck.full), ["c"]);
  assert.deepEqual(ids(deck.shelf).toSorted(), ["c", "old"]);
});

test("held chats are last to leave a full deck", () => {
  const rows = [row("pr", 10, { openPr: true }), row("a", 0.1), row("b", 0.2)];
  const deck = buildDeck(rows, [], NOW, 2, RULE);

  assert.ok(ids(deck.cards).includes("pr"));
});
