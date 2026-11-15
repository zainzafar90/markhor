import assert from "node:assert/strict";
import { test } from "node:test";

import { STATUS_WORD, type RunOutcome } from "../status/chat-status.ts";
import { rowSignal } from "./sidebar-row-signal.ts";
import { isShelved, SHELVE_AFTER_MS, type SidebarRow } from "./sidebar-rows.ts";

const NOW = Date.parse("2026-10-24T12:00:00Z");
const OLD = new Date(NOW - SHELVE_AFTER_MS - 1).toISOString();
const RECENT = new Date(NOW - SHELVE_AFTER_MS + 60_000).toISOString();

function row(partial: Partial<SidebarRow>): SidebarRow {
  return {
    id: "a",
    title: "Chat",
    status: "idle",
    attention: null,
    lastActivityAt: OLD,
    known: true,
    unread: false,
    ...partial,
  };
}

test("a chat shelves when idle, read, needing nothing and quiet for three days", () => {
  assert.equal(isShelved(row({}), NOW), true);
  assert.equal(isShelved(row({ lastActivityAt: RECENT }), NOW), false);
  assert.equal(isShelved(row({ status: "queued" }), NOW), false);
  assert.equal(isShelved(row({ status: "paused" }), NOW), false);
  assert.equal(isShelved(row({ attention: "recovery" }), NOW), false);
  assert.equal(isShelved(row({ known: false, status: "creating" }), NOW), false);
  assert.equal(isShelved(row({ lastActivityAt: "not a date" }), NOW), false);
  assert.equal(isShelved(row({ lastActivityAt: null }), NOW), false);
  assert.equal(isShelved(row({ unread: true }), NOW), false);
});

function signal(partial: Partial<SidebarRow>): ReturnType<typeof rowSignal> {
  return rowSignal(row(partial));
}

test("each row shows one signal, attention says what it waits on, idle shows none", () => {
  assert.deepEqual(signal({ status: "needs_attention", attention: "question" }), {
    kind: "attention",
    label: "Needs answer",
    short: "Answer",
  });
  assert.deepEqual(signal({ status: "needs_attention", attention: "approval" }), {
    kind: "attention",
    label: "Needs approval",
    short: "Approve",
  });
  assert.deepEqual(signal({ status: "needs_attention", attention: "recovery" }), {
    kind: "attention",
    label: "Needs recovery",
    short: "Recover",
  });
  assert.deepEqual(signal({ status: "running" }), { kind: "running" });
  assert.deepEqual(signal({ status: "failed" }), {
    kind: "note",
    label: "Not created",
    tone: "danger",
  });
  assert.deepEqual(signal({}), { kind: "none" });
});

function pausedWord(outcome: RunOutcome | null): string | undefined {
  const found = rowSignal({ ...row({ status: "paused" }), outcome });

  return found.kind === "note" ? found.label : undefined;
}

test("a paused chat reads the same word as the desktop status ring", () => {
  assert.equal(pausedWord(null), STATUS_WORD.stopped);
  assert.equal(pausedWord("interrupted"), STATUS_WORD.stopped);
  assert.equal(pausedWord("completed"), STATUS_WORD.stopped);
  assert.equal(pausedWord("failed"), STATUS_WORD.failed);
});

test("a longer window keeps old chats active", () => {
  assert.equal(isShelved(row({}), NOW, SHELVE_AFTER_MS * 2), false);
  assert.equal(isShelved(row({}), NOW, SHELVE_AFTER_MS / 2), true);
});
