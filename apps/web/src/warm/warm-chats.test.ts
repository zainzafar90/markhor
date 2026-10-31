import assert from "node:assert/strict";
import { test } from "node:test";

import type { EventBody, MarkhorEvent } from "../contract/run/event-contract.ts";
import { readWarmChatsReply } from "../contract/conversation/warm-chats-contract.ts";
import { staleKeys } from "../environments/env-invalidation.ts";
import { mockWarmIds } from "../mock/mock-warm.ts";
import { asWarmChoice, settingsFor, warmChoice } from "./warm-choice.ts";

const ENV = "0192f0c0-0000-7000-8000-000000000001";
const CHAT = "0192f0c0-0000-7000-8000-000000000002";

function event(chat: string, body: EventBody): MarkhorEvent {
  return {
    environment_id: ENV,
    journal_generation: 1,
    seq: 1,
    conversation_id: chat,
    run_id: null,
    command_id: null,
    at: "2026-10-25T00:00:00Z",
    ...body,
  };
}

const completed = (chat: string): MarkhorEvent =>
  event(chat, { type: "run.ended", data: { status: "completed", error: null } });

test("the server reply reads back and rejects a cap it does not know", () => {
  const reply = { environment_id: ENV, enabled: true, cap: "two", idle_minutes: 30, warm: [CHAT] };

  assert.deepEqual(readWarmChatsReply(reply).warm, [CHAT]);
  assert.throws(() => readWarmChatsReply({ ...reply, cap: "three" }));
  assert.throws(() => readWarmChatsReply({ ...reply, warm: ["not-a-uuid"] }));
});

test("turning warm chats off keeps the cap so on restores it", () => {
  const current = { enabled: true, cap: "five" } as const;
  const off = settingsFor("off", current);

  assert.deepEqual(off, { enabled: false, cap: "five" });
  assert.equal(warmChoice(off), "off");
  assert.deepEqual(settingsFor("unlimited", off), { enabled: true, cap: "unlimited" });
  assert.equal(asWarmChoice("three"), null);
});

test("a run start, end or settings change refreshes the warm list", () => {
  const warmKey = ["env", "mac", "warm-chats"];

  assert.ok(staleKeys("mac", completed(CHAT)).some((key) => key[2] === warmKey[2]));
  assert.ok(
    !staleKeys("mac", event(CHAT, { type: "queue.resumed", data: { reason: "x" } })).some(
      (key) => key[2] === warmKey[2],
    ),
  );
});

test("the mock keeps the newest completed chats up to the cap", () => {
  const [a, b, c] = ["a", "b", "c"];
  const events = [completed(a), completed(b), completed(c)];

  assert.deepEqual(mockWarmIds(events, { enabled: true, cap: "two" }), [c, b]);
  assert.deepEqual(mockWarmIds(events, { enabled: false, cap: "two" }), []);
});
