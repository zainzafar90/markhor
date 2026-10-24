import assert from "node:assert/strict";
import { test } from "node:test";

import type { ConversationSummary } from "../contract/conversation-contract.ts";
import { rowSignal } from "./sidebar-row-signal.ts";
import {
  isSettled,
  SETTLED_AFTER_MS,
  sidebarRows,
  sidebarSections,
  visibleChatIds,
  type SidebarRow,
} from "./sidebar-rows.ts";

const NOW = Date.parse("2026-10-24T12:00:00Z");
const OLD = new Date(NOW - SETTLED_AFTER_MS - 1).toISOString();
const RECENT = new Date(NOW - SETTLED_AFTER_MS + 60_000).toISOString();

function row(partial: Partial<SidebarRow>): SidebarRow {
  return {
    id: "a",
    title: "Chat",
    status: "idle",
    attention: null,
    lastActivityAt: OLD,
    known: true,
    ...partial,
  };
}

test("a chat settles when idle, needing nothing and quiet for three days", () => {
  assert.equal(isSettled(row({}), NOW), true);
  assert.equal(isSettled(row({ lastActivityAt: RECENT }), NOW), false);
  assert.equal(isSettled(row({ status: "queued" }), NOW), false);
  assert.equal(isSettled(row({ status: "paused" }), NOW), false);
  assert.equal(isSettled(row({ attention: "recovery" }), NOW), false);
  assert.equal(isSettled(row({ known: false, status: "creating" }), NOW), false);
  assert.equal(isSettled(row({ lastActivityAt: "not a date" }), NOW), false);
  assert.equal(isSettled(row({ lastActivityAt: null }), NOW), false);
});

test("sections keep list order and shortcuts skip a closed fold", () => {
  const rows = [row({ id: "old" }), row({ id: "new", lastActivityAt: RECENT })];
  const sections = sidebarSections(rows, NOW);

  assert.deepEqual(
    sections.active.map((item) => item.id),
    ["new"],
  );
  assert.deepEqual(
    sections.settled.map((item) => item.id),
    ["old"],
  );
  assert.deepEqual(visibleChatIds(sections, false), ["new"]);
  assert.deepEqual(visibleChatIds(sections, true), ["new", "old"]);
});

test("rows put chats being created first and carry attention", () => {
  const summary: ConversationSummary = {
    conversation_id: "known",
    title: "Known",
    status: "needs_attention",
    last_activity_at: RECENT,
    queue_paused_reason: null,
    harness: "claude",
    attention: "question",
    project_id: null,
    worktree_id: null,
    archived: false,
  };
  const rows = sidebarRows([summary], new Map([["pending", { kind: "creating", harness: null }]]));

  assert.deepEqual(
    rows.map((item) => [item.id, item.status, item.attention]),
    [
      ["pending", "creating", null],
      ["known", "needs_attention", "question"],
    ],
  );
});

function signal(partial: Partial<SidebarRow>): ReturnType<typeof rowSignal> {
  return rowSignal(row(partial));
}

test("each row shows one signal, and attention says what it waits on", () => {
  assert.deepEqual(signal({ status: "needs_attention", attention: "question" }), {
    kind: "attention",
    label: "Needs answer",
  });
  assert.deepEqual(signal({ status: "needs_attention", attention: "approval" }), {
    kind: "attention",
    label: "Needs approval",
  });
  assert.deepEqual(signal({ status: "needs_attention", attention: "recovery" }), {
    kind: "attention",
    label: "Needs recovery",
  });
  assert.deepEqual(signal({ status: "running" }), { kind: "running" });
  assert.deepEqual(signal({ status: "failed" }), {
    kind: "note",
    label: "Not created",
    tone: "danger",
  });
  assert.deepEqual(signal({}), { kind: "time", at: OLD });
  assert.deepEqual(signal({ lastActivityAt: null }), { kind: "none" });
});
