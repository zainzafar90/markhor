import assert from "node:assert/strict";
import { test } from "node:test";

import type { EventBody, MarkhorEvent } from "../contract/run/event-contract.ts";
import { gitActionStaleKeys, staleKeys } from "./env-invalidation.ts";

function event(body: EventBody): MarkhorEvent {
  return {
    environment_id: "e",
    journal_generation: 1,
    seq: 1,
    conversation_id: null,
    run_id: null,
    command_id: null,
    at: "2026-10-24T00:00:00Z",
    ...body,
  };
}

test("a reconnect refreshes everything of that environment only", () => {
  assert.deepEqual(staleKeys("mac", null), [["env", "mac"]]);
});

test("undoing a rewind refreshes turn diff scopes and timeline previews, not patches", () => {
  const body = event({ type: "conversation.rewind_undone", data: { rewind_id: "r" } });
  const keys = staleKeys("vps", { ...body, conversation_id: "c1" });

  assert.ok(keys.some((key) => key.join("/") === "env/vps/turn-diffs/c1"));
  assert.ok(!keys.some((key) => key[2] === "turn-patches"));
  assert.ok(keys.some((key) => key.join("/") === "env/vps/timeline/c1"));
});

test("a pr.updated event leaves every PR read to the targeted refresh, and keeps patches and the chat list", () => {
  const keys = staleKeys(
    "vps",
    event({
      type: "pr.updated",
      data: { repo: "z/r", number: 12, head: null, parts: ["checks"] },
    }),
  );

  assert.ok(!keys.some((key) => key.join("/") === "env/vps/pr"));
  assert.ok(!keys.some((key) => key[2] === "pr-patches"));
  assert.ok(!keys.some((key) => key.join("/") === "env/vps/conversations"));
});

test("git lists refresh only on git-related events", () => {
  const queued = staleKeys("vps", event({ type: "queue.resumed", data: { reason: "x" } }));
  const ended = staleKeys(
    "vps",
    event({ type: "run.ended", data: { status: "completed", error: null } }),
  );
  const removed = staleKeys("vps", event({ type: "project.removed", data: { project_id: "p" } }));

  assert.deepEqual(queued, [["env", "vps", "conversations"]]);
  assert.ok(ended.some((key) => key[2] === "diff"));
  assert.ok(ended.some((key) => key[2] === "worktrees"));
  assert.ok(removed.some((key) => key[2] === "projects"));
  assert.ok(!removed.some((key) => key[2] === "diff"));
});

test("a finished run refreshes only its own chat's usage", () => {
  const body = event({ type: "run.ended", data: { status: "completed", error: null } });
  const ended = staleKeys("vps", { ...body, conversation_id: "c1" });

  assert.ok(ended.some((key) => key.join("/") === "env/vps/chat-usage/c1"));
  assert.ok(!ended.some((key) => key[2] === "chat-usage" && key[3] !== "c1"));
});

test("a run that never ends still refreshes its chat's usage on start and unknown outcome", () => {
  const started = event({ type: "run.started", data: { native_session_id: "n", model: "m" } });
  const unknown = event({ type: "run.dispatch_unknown", data: { reason: "timed out" } });

  for (const body of [started, unknown]) {
    const keys = staleKeys("vps", { ...body, conversation_id: "c1" });

    assert.ok(keys.some((key) => key.join("/") === "env/vps/chat-usage/c1"));
  }
});

test("events that leave the chat list alone do not refresh it", () => {
  const events = [
    event({ type: "message.bookmarked", data: { block_id: "b", bookmarked: true } }),
    event({ type: "git.progress", data: { action: "push", phase: "push", state: "started" } }),
  ];

  for (const body of events) {
    const keys = staleKeys("vps", { ...body, conversation_id: "c1" });

    assert.ok(!keys.some((key) => key[2] === "conversations"));
  }
});

test("a git action refreshes git data only", () => {
  const keys = gitActionStaleKeys("vps").map((key) => key.join("/"));

  assert.deepEqual(keys, [
    "env/vps/worktrees",
    "env/vps/diff",
    "env/vps/git-status",
    "env/vps/archived",
    "env/vps/git-refresh",
  ]);
});
