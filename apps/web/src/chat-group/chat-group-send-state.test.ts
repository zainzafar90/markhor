import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatGroupReply } from "../contract/conversation/chat-group-contract.ts";
import { nextSendState } from "./chat-group-send-state.ts";

function reply(states: ("started" | "failed")[]): ChatGroupReply {
  return {
    environment_id: "01920000-0000-7000-8000-00000000e001",
    replayed: false,
    group: {
      group_id: "01920000-0000-7000-8000-00000000f001",
      title: "Fix it",
      placement: "worktree",
      project_id: null,
      created_at: "2026-10-26T10:00:00Z",
      members: states.map((state, position) => ({
        position,
        conversation_id: `01920000-0000-7000-8000-00000000c00${position}`,
        command_id: `01920000-0000-7000-8000-00000000a00${position}`,
        label: `Agent ${position}`,
        harness: "claude",
        model: null,
        effort: null,
        state,
        failure: state === "failed" ? "not enabled" : null,
        worktree_id: null,
      })),
    },
  };
}

test("every member started is done and the saved request can go", () => {
  const next = nextSendState({ kind: "sent", reply: reply(["started", "started"]) }, "Mac");

  assert.equal(next.state.kind, "done");
  assert.equal(next.keepRequest, false);
});

test("one failed member is partial and the request is kept, so Retry can reuse its ids", () => {
  const next = nextSendState({ kind: "sent", reply: reply(["started", "failed"]) }, "Mac");

  assert.equal(next.state.kind, "partial");
  assert.equal(next.keepRequest, true);
});

test("a lost reply keeps the request and offers Retry, since the group may exist", () => {
  const next = nextSendState(
    { kind: "failed", failure: { kind: "unknown", reason: "network error: dropped" } },
    "Mac",
  );

  assert.deepEqual(
    [next.state.kind === "failed" && next.state.retryable, next.keepRequest],
    [true, true],
  );
});

test("a refusal drops the request and offers no Retry, since the same body is refused again", () => {
  const next = nextSendState(
    {
      kind: "failed",
      failure: {
        kind: "rejected",
        status: 400,
        retryAfterMs: null,
        error: { environment_id: null, error: "invalid", message: "too many targets" },
      },
    },
    "Mac",
  );

  assert.deepEqual(
    [next.state.kind === "failed" && next.state.retryable, next.keepRequest],
    [false, false],
  );
});

test("a 401 keeps the request, so Send can go again once the browser is paired", () => {
  const next = nextSendState({ kind: "unauthorized" }, "Mac");

  assert.equal(next.keepRequest, true);
  assert.equal(next.state.kind, "failed");
});
