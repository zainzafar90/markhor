import assert from "node:assert/strict";
import { test } from "node:test";

import { newChatPlace } from "./new-chat-project.ts";
import type { ChatRow } from "./sidebar-chat-rows.ts";
import type { CreationState } from "./use-conversation-creator.ts";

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

const NONE = new Map<string, CreationState>();

test("the open chat's environment and project win", () => {
  const rows = [
    row("a", { projectId: "p1" }),
    row("b", { projectId: "p2", envKey: "vps", lastActivityAt: "2026-10-29T11:00:00Z" }),
  ];

  assert.deepEqual(newChatPlace(rows, NONE, "a", "mac"), { envKey: "mac", projectId: "p1" });
});

test("a projectless chat on another machine stays projectless there", () => {
  const rows = [
    row("a", { envKey: "vps" }),
    row("b", { projectId: "p2", lastActivityAt: "2026-10-29T11:00:00Z" }),
  ];

  assert.deepEqual(newChatPlace(rows, NONE, "a", "mac"), { envKey: "vps", projectId: null });
});

test("a chat still being created keeps its target placement", () => {
  const creations = new Map<string, CreationState>([
    ["n", { kind: "creating", envKey: "vps", harness: null, projectId: "p9", mode: null }],
  ]);

  assert.deepEqual(newChatPlace([row("a", { projectId: "p1" })], creations, "n", "mac"), {
    envKey: "vps",
    projectId: "p9",
  });
});

test("with no open chat the last active chat's placement is used", () => {
  const rows = [
    row("a", { projectId: "p1" }),
    row("b", { envKey: "vps", lastActivityAt: "2026-10-29T11:00:00Z" }),
  ];

  assert.deepEqual(newChatPlace(rows, NONE, null, "mac"), { envKey: "vps", projectId: null });
  assert.deepEqual(newChatPlace([], NONE, null, "mac"), { envKey: "mac", projectId: null });
});
