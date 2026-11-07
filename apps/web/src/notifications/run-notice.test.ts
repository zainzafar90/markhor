import assert from "node:assert/strict";
import { test } from "node:test";

import type { EventBody, MarkhorEvent } from "../contract/run/event-contract.ts";
import { runNotice, type NoticeContext } from "./run-notice.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";

function event(body: EventBody): MarkhorEvent {
  return {
    environment_id: "env",
    journal_generation: 1,
    seq: 9,
    conversation_id: CHAT,
    run_id: null,
    command_id: null,
    at: "2026-10-25T12:00:00Z",
    ...body,
  };
}

const AWAY: NoticeContext = {
  allowed: true,
  hidden: true,
  openChat: CHAT,
  title: "Fix flaky queue",
};
const ENDED = event({ type: "run.ended", data: { status: "completed", error: null } });

test("a finished, failed or waiting run notifies with the chat title", () => {
  const failed = event({ type: "run.ended", data: { status: "failed", error: "boom" } });
  const approval = event({
    type: "run.approval_requested",
    data: {
      approval_id: "a",
      tool_name: "Bash",
      summary: "rm -rf build",
      can_allow_session: false,
    },
  });
  const question = event({
    type: "run.question_asked",
    data: { question_id: "q", questions: [] },
  });

  assert.deepEqual(runNotice(ENDED, AWAY), {
    conversationId: CHAT,
    tag: `markhor:${CHAT}`,
    title: "Fix flaky queue",
    body: "Finished",
  });
  assert.equal(runNotice(failed, AWAY)?.body, "Failed");
  assert.equal(runNotice(approval, AWAY)?.body, "Needs approval: Bash");
  assert.equal(runNotice(question, AWAY)?.body, "Needs an answer");
});

test("an unknown outcome pauses the queue so it notifies", () => {
  const unknown = event({ type: "run.dispatch_unknown", data: { reason: "timeout" } });

  assert.equal(runNotice(unknown, AWAY)?.body, "Needs attention");
});

test("nothing notifies while you are looking at that chat", () => {
  assert.equal(runNotice(ENDED, { ...AWAY, hidden: false }), null);
  assert.equal(runNotice(ENDED, { ...AWAY, hidden: false, openChat: "other" })?.body, "Finished");
});

test("nothing notifies when switched off or not permitted", () => {
  assert.equal(runNotice(ENDED, { ...AWAY, allowed: false }), null);
});

test("stopping a run yourself or streaming text never notifies", () => {
  const stopped = event({ type: "run.ended", data: { status: "interrupted", error: null } });
  const text = event({ type: "run.text", data: { block_id: "b", text: "hi" } });

  assert.equal(runNotice(stopped, AWAY), null);
  assert.equal(runNotice(text, AWAY), null);
});

test("an unknown title falls back to a plain label", () => {
  assert.equal(runNotice(ENDED, { ...AWAY, title: null })?.title, "Chat");
});
