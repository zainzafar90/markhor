import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { boxLine, changedChats, noteReturns, summaryLine } from "./away-changes.ts";
import { reasonOf } from "./away-reason.ts";

const SINCE = Date.UTC(2026, 9, 29, 1, 27);
const AFTER = new Date(SINCE + 60_000).toISOString();
const BEFORE = new Date(SINCE - 60_000).toISOString();

function row(id: string, patch: Partial<ChatRow> = {}): ChatRow {
  return {
    id,
    title: id,
    status: "idle",
    attention: null,
    lastActivityAt: AFTER,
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
    ...patch,
  };
}

test("each status maps to its reason", () => {
  assert.equal(reasonOf(row("a", { status: "needs_attention" }), SINCE, undefined), "asked");
  assert.equal(reasonOf(row("a", { status: "failed" }), SINCE, undefined), "failed");
  assert.equal(reasonOf(row("a", { unread: true }), SINCE, undefined), "finished");
  assert.equal(reasonOf(row("a", { status: "running" }), SINCE, undefined), "reported");
});

test("a read idle chat, or activity before you left, is not a change", () => {
  assert.equal(reasonOf(row("a"), SINCE, undefined), null);
  assert.equal(
    reasonOf(row("a", { status: "failed", lastActivityAt: BEFORE }), SINCE, undefined),
    null,
  );
  assert.equal(reasonOf(row("a", { known: false, unread: true }), SINCE, undefined), null);
});

test("a shelf return after you left is back, an older one is not", () => {
  assert.equal(reasonOf(row("a", { lastActivityAt: BEFORE }), SINCE, SINCE + 5), "back");
  assert.equal(reasonOf(row("a", { lastActivityAt: BEFORE }), SINCE, SINCE - 5), null);
});

test("a status reason beats back", () => {
  assert.equal(reasonOf(row("a", { status: "failed" }), SINCE, SINCE + 5), "failed");
});

test("changed chats come most urgent first, newest first within a reason", () => {
  const rows = [
    row("old-done", { unread: true }),
    row("run", { status: "running" }),
    row("fail", { status: "failed" }),
    row("new-done", { unread: true, lastActivityAt: new Date(SINCE + 120_000).toISOString() }),
    row("ask", { status: "needs_attention" }),
    row("quiet"),
  ];
  const ids = changedChats(rows, SINCE, new Map()).map((entry) => entry.id);

  assert.deepEqual(ids, ["ask", "fail", "new-done", "old-done", "run"]);
});

test("the count lines", () => {
  const entries = changedChats(
    [
      row("a", { status: "needs_attention" }),
      row("b", { status: "failed" }),
      row("c", { unread: true }),
      row("d", { unread: true }),
      row("e", { status: "running" }),
    ],
    SINCE,
    new Map(),
  );

  assert.equal(summaryLine(entries), "1 needs you, 1 failed, 2 finished, 1 still working");
  assert.equal(boxLine(entries), "5 chats changed. 1 needs you, 1 failed.");
});

test("a chat seen leaving the shelf is noted once", () => {
  const backAt = new Map<string, number>();
  const shelved = noteReturns(new Set(), [row("a", { snoozed: true })], 10, backAt);

  assert.equal(backAt.size, 0);
  assert.deepEqual([...shelved], ["mac:a"]);

  noteReturns(shelved, [row("a")], 20, backAt);

  assert.equal(backAt.get("mac:a"), 20);
});

test("a finished open chat counts even when its output is already marked read", () => {
  const before = [row("open", { outputSeq: 4, lastActivityAt: BEFORE })];
  const fresh = [row("open", { outputSeq: 5, unread: false })];
  const entries = changedChats(fresh, SINCE, new Map(), SINCE + 120_000, before);

  assert.deepEqual(
    entries.map((entry) => [entry.id, entry.reason]),
    [["open", "finished"]],
  );
});

test("old output and changes after the return stay out of the break", () => {
  const before = [row("old-output", { outputSeq: 4, lastActivityAt: BEFORE })];
  const fresh = [
    row("old-output", { outputSeq: 4 }),
    row("after-return", { status: "needs_attention", lastActivityAt: AFTER }),
  ];

  assert.deepEqual(changedChats(fresh, SINCE, new Map(), SINCE + 30_000, before), []);
  assert.deepEqual(changedChats(fresh.slice(0, 1), SINCE, new Map(), SINCE + 120_000, before), []);
});
