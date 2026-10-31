import assert from "node:assert/strict";
import { test } from "node:test";

import { readConversationList } from "../contract/conversation/conversation-contract.ts";
import { nextUp } from "../deck/card/deck-next-up.ts";
import { chatStatus } from "../status/chat-status.ts";
import { chat, env, NOW, OLD } from "./sidebar-groups-fixture.ts";
import { summaryRows } from "./sidebar-chat-rows.ts";

const UNREAD = { seen_seq: 0, pinned: false, snooze: null };

test("a failed outcome shows Failed with its reason on the row", () => {
  const failed = {
    ...chat("failed", null, OLD),
    output_seq: 5,
    marks: UNREAD,
    status: "paused" as const,
    last_run_outcome: { status: "failed" as const, reason: "Agent error" },
  };
  const [row] = summaryRows(env({ chats: [failed] }), NOW);

  assert.equal(chatStatus(row!), "failed");
  assert.equal(row?.failReason, "Agent error");
});

test("an interrupted outcome reads Stopped and a missing one reads as before", () => {
  const base = { ...chat("a", null, OLD), output_seq: 5, marks: UNREAD };
  const [stopped, older] = summaryRows(
    env({
      chats: [
        { ...base, last_run_outcome: { status: "interrupted" as const } },
        { ...base, conversation_id: "b" },
      ],
    }),
    NOW,
  );

  assert.equal(chatStatus(stopped!), "stopped");
  assert.equal(chatStatus(older!), "done");
  assert.equal(older?.outcome, undefined);
  assert.equal(older?.ask, undefined);
});

test("next up reaches a failed chat once the outcome is known", () => {
  const failed = {
    ...chat("failed", null, OLD),
    status: "paused" as const,
    last_run_outcome: { status: "failed" as const },
  };

  assert.equal(nextUp(summaryRows(env({ chats: [failed] }), NOW), null)?.id, "failed");
});

test("a pending approval from the summary becomes the row's ask", () => {
  const waiting = {
    ...chat("wait", null, OLD),
    status: "needs_attention" as const,
    attention: "approval" as const,
    pending_ask: { kind: "approval" as const, approval_id: "a1", summary: "touch x" },
  };
  const [row] = summaryRows(env({ chats: [waiting] }), NOW);

  assert.deepEqual(row?.ask, { kind: "approval", approvalId: "a1", summary: "touch x" });
});

test("the list reader keeps the outcome and the ask and refuses a bad ask", () => {
  const id = "01920000-0000-7000-8000-00000000c001";
  const summary = {
    conversation_id: id,
    title: "t",
    status: "needs_attention",
    last_activity_at: "2026-10-24T03:00:00Z",
    queue_paused_reason: null,
    harness: "claude",
    default_model: "default",
    settings_revision: 0,
    permission_mode: "ask",
    plan: "off",
    effort: "default",
    attention: "approval",
    project_id: null,
    worktree_id: null,
    archived: false,
    output_seq: 0,
    marks: { seen_seq: 0, pinned: false, snooze: null },
    last_run_outcome: { status: "failed", reason: "boom" },
    pending_ask: { kind: "approval", approval_id: id, summary: "go" },
  };
  const read = (value: unknown) =>
    readConversationList({ environment_id: id, conversations: [value] }).conversations[0];

  assert.deepEqual(read(summary)?.last_run_outcome, { status: "failed", reason: "boom" });
  assert.deepEqual(read(summary)?.pending_ask, {
    kind: "approval",
    approval_id: id,
    summary: "go",
  });
  assert.throws(() => read({ ...summary, pending_ask: { kind: "approval", summary: "go" } }));
  assert.throws(() => read({ ...summary, last_run_outcome: { status: "lost" } }));
});
