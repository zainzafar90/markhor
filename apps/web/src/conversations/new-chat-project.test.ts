import assert from "node:assert/strict";
import { test } from "node:test";

import { newChatProject } from "./new-chat-project.ts";
import type { ChatRow } from "./sidebar-chat-rows.ts";

function row(id: string, over: Partial<ChatRow> = {}): ChatRow {
  return {
    id,
    title: id,
    status: "idle",
    attention: null,
    lastActivityAt: "2026-10-29T10:00:00Z",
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

test("the open chat's project wins", () => {
  const rows = [
    row("a", { projectId: "p1" }),
    row("b", { projectId: "p2", envKey: "vps", lastActivityAt: "2026-10-29T11:00:00Z" }),
  ];

  assert.deepEqual(newChatProject(rows, "a"), { envKey: "mac", projectId: "p1" });
});

test("an open chat without a project falls back to the most recent one", () => {
  const rows = [
    row("a"),
    row("b", { projectId: "p1" }),
    row("c", { projectId: "p2", lastActivityAt: "2026-10-29T11:00:00Z" }),
  ];

  assert.deepEqual(newChatProject(rows, "a"), { envKey: "mac", projectId: "p2" });
});

test("no project anywhere stays projectless", () => {
  assert.equal(newChatProject([row("a")], "a"), null);
  assert.equal(newChatProject([], null), null);
});
