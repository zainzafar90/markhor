import assert from "node:assert/strict";
import { test } from "node:test";

import { includingArchived } from "./onboarding-archived-facts.ts";
import { gateDecision, type ChatFacts } from "./onboarding-gate.ts";

const LIVE: ChatFacts = { current: "ready", settled: true, anyChats: false };

test("archived chats prevent automatic onboarding on a returning device", () => {
  const chats = includingArchived(LIVE, [{ isPending: false, isError: false, data: [{}] }]);

  assert.deepEqual(gateDecision({ record: { kind: "none" }, chats }), { kind: "finish-silently" });
});

test("an unknown archive list cannot be treated as a new server", () => {
  const chats = includingArchived(LIVE, [{ isPending: false, isError: true }]);

  assert.deepEqual(gateDecision({ record: { kind: "none" }, chats }), { kind: "wait" });
});

test("a slow peer archive offers nonblocking setup once the current server is known", () => {
  const chats = includingArchived(LIVE, [
    { isPending: false, isError: false, data: [] },
    { isPending: true, isError: false },
  ]);

  assert.deepEqual(gateDecision({ record: { kind: "none" }, chats }), {
    kind: "offer-resume",
    step: "welcome",
  });
});
