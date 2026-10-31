import assert from "node:assert/strict";
import { test } from "node:test";

import { setup } from "../../send/send-outbox-harness.ts";
import { CONVERSATION, ENVIRONMENT, scriptedApi, settle } from "../../send/send-test-kit.ts";
import { NO_EXTRAS } from "../../send/send-entry.ts";
import type { Outbox } from "../../send/send-outbox.ts";
import { queuePeekReply, replyDraft } from "./deck-reply-model.ts";

test("a failed peek send retains the exact draft; only a queued send clears it", () => {
  const draft = "  keep this reply\n";

  assert.equal(replyDraft(draft, { kind: "failed", message: "Not sent" }), draft);
  assert.equal(replyDraft(draft, { kind: "idle" }), draft);
  assert.equal(replyDraft(draft, { kind: "sent" }), "");
});

test("peek send returns a failure before clearing a draft when connecting or storage fails", (context) => {
  context.mock.method(console, "error", () => {});
  const calls: unknown[][] = [];
  const outbox = {
    send(...args: Parameters<Outbox["send"]>): ReturnType<Outbox["send"]> {
      calls.push(args);
      throw new Error("storage blocked");
    },
  };

  const connecting = queuePeekReply(outbox, null, "chat", "draft");

  assert.equal(connecting.kind, "failed");
  assert.equal(calls.length, 0);
  assert.equal(replyDraft("draft", connecting), "draft");
  const failed = queuePeekReply(outbox, "env", "chat", "draft");

  assert.equal(failed.kind, "failed");
  assert.equal(replyDraft("draft", failed), "draft");
  assert.deepEqual(calls, [["chat", "draft", "env", null, NO_EXTRAS]]);
});

test("peek send clears only after the real outbox saved its queued entry", async () => {
  const { outbox, storage } = setup(scriptedApi([]));

  try {
    const queued = queuePeekReply(outbox, ENVIRONMENT, CONVERSATION, "hello");

    assert.equal(queued.kind, "sent");
    assert.equal(storage.items.size, 1);
    assert.equal(replyDraft("hello", queued), "");
    await settle();
    outbox.close();
    const closed = queuePeekReply(outbox, ENVIRONMENT, CONVERSATION, "another");

    assert.equal(closed.kind, "failed");
    assert.equal(replyDraft("another", closed), "another");
  } finally {
    outbox.close();
  }
});
