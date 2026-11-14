import assert from "node:assert/strict";
import { test } from "node:test";

import type { OutboxEntry } from "../../send/send-entry.ts";
import type { TranscriptPhase } from "../../transcript/run/transcript-phase.ts";
import { hasLocalSend, isLatestReady, repliesLocked } from "./next-step-gate.ts";

test("replies lock after a tap and while the send is blocked", () => {
  assert.equal(repliesLocked(null, "b1", false), false);
  assert.equal(repliesLocked("b1", "b1", false), true);
  assert.equal(repliesLocked("b0", "b1", false), false);
  assert.equal(repliesLocked(null, "b1", true), true);
});

const ready = (window: "latest" | "history"): TranscriptPhase => ({
  kind: "ready",
  hasOlder: true,
  older: { kind: "idle" },
  window,
});

function entry(conversationId: string, kind: "pending" | "broken" = "pending"): OutboxEntry {
  return { kind, conversationId } as unknown as OutboxEntry;
}

test("only a ready latest window can show the box", () => {
  assert.equal(isLatestReady(ready("latest")), true);
  assert.equal(isLatestReady(ready("history")), false);
  assert.equal(isLatestReady({ kind: "loading" }), false);
  assert.equal(isLatestReady({ kind: "syncing" }), false);
  assert.equal(isLatestReady({ kind: "error", message: "x" }), false);
});

test("a pending send in this chat hides the box, others do not", () => {
  assert.equal(hasLocalSend([entry("c1")], "c1"), true);
  assert.equal(hasLocalSend([entry("c2")], "c1"), false);
  assert.equal(hasLocalSend([entry("c1", "broken")], "c1"), false);
  assert.equal(hasLocalSend([], "c1"), false);
});
