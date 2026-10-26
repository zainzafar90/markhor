import assert from "node:assert/strict";
import { test } from "node:test";

import type { EventBody, ZenroEvent } from "../contract/event-contract.ts";
import { staleKeys } from "./env-invalidation.ts";

function event(body: EventBody): ZenroEvent {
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

test("undoing a rewind refreshes turn diff scopes, patches and timeline previews", () => {
  const body = event({ type: "conversation.rewind_undone", data: { rewind_id: "r" } });
  const keys = staleKeys("vps", { ...body, conversation_id: "c1" });

  assert.ok(keys.some((key) => key.join("/") === "env/vps/turn-diffs/c1"));
  assert.ok(keys.some((key) => key.join("/") === "env/vps/turn-patches/c1"));
  assert.ok(keys.some((key) => key.join("/") === "env/vps/timeline/c1"));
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
