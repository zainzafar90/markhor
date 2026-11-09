import assert from "node:assert/strict";
import { test } from "node:test";

import type { ScheduleTaskView } from "../../contract/schedule/schedule-task-contract.ts";
import { worktreeBadge } from "../worktree-badge.ts";
import { activityByChat, heldChats } from "./worktree-held.ts";

const NOW = Date.parse("2026-11-08T12:00:00Z");

function task(patch: Partial<ScheduleTaskView>): ScheduleTaskView {
  return {
    task_id: "t1",
    name: "Resume",
    prompt: "go",
    schedule: { kind: "once", at: "2026-11-09T00:00" },
    time_zone: "UTC",
    target: { kind: "chat", conversation_id: "chat-1" },
    enabled: true,
    created_by: "person",
    version: 1,
    next_due_at: "2026-11-09T00:00:00Z",
    paused_reason: null,
    catch_up_minutes: 60,
    limit_guard_percent: 90,
    moved_on_seq: 4,
    created_at: "2026-11-08T00:00:00Z",
    last_run: null,
    ...patch,
  };
}

const clean = {
  state: "active" as const,
  uncommitted: 0,
  unpushed: 0,
  created_at: "2026-09-01T00:00:00Z",
};

test("only a waiting once-task aimed at a chat holds it", () => {
  assert.deepEqual([...heldChats([task({})])], ["chat-1"]);
  assert.equal(heldChats([task({ enabled: false })]).size, 0);
  assert.equal(heldChats([task({ schedule: { kind: "every", minutes: 60 } })]).size, 0);
  assert.equal(
    heldChats([
      task({
        target: {
          kind: "new_chat",
          project_id: "p",
          mode: "worktree",
          harness: null,
          model: null,
          effort: null,
        },
      }),
    ]).size,
    0,
  );
});

test("a person's own once-task on a chat does not hold it", () => {
  assert.equal(heldChats([task({ moved_on_seq: null })]).size, 0);
});

test("a held chat never reads as stale, a free one does", () => {
  const chats = [{ conversation_id: "chat-1", last_activity_at: "2026-10-01T00:00:00Z" }];
  const free = activityByChat(chats, new Set(), NOW).get("chat-1") ?? null;
  const held = activityByChat(chats, new Set(["chat-1"]), NOW).get("chat-1") ?? null;

  assert.equal(worktreeBadge(clean, free, NOW, 14)?.kind, "stale");
  assert.equal(worktreeBadge(clean, held, NOW, 14), null);
});
