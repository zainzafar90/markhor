import assert from "node:assert/strict";
import { test } from "node:test";

import { chatFacts, gateDecision, type GateInput } from "./onboarding-gate.ts";

const FRESH: GateInput = {
  record: { kind: "none" },
  chats: { current: "ready", settled: true, anyChats: false },
};

test("a fresh device meeting a server with no chats gets the welcome", () => {
  assert.deepEqual(gateDecision(FRESH), { kind: "show", step: "welcome" });
});

test("a fresh device meeting a server with chats is marked done and sees nothing, so existing users are never blocked", () => {
  const input: GateInput = { ...FRESH, chats: { current: "ready", settled: true, anyChats: true } };

  assert.deepEqual(gateDecision(input), { kind: "finish-silently" });
});

test("a chat on a hub peer alone counts, because the device reaches that server too", () => {
  const chat = [{ conversation_id: "c1" }];
  const facts = chatFacts({ kind: "ready" }, true, [
    { chats: [] },
    { chats: chat },
    { chats: null },
  ]);

  assert.deepEqual(facts, { current: "ready", settled: true, anyChats: true });
  assert.equal(
    chatFacts({ kind: "ready" }, true, [{ chats: [] }, { chats: null }]).anyChats,
    false,
  );
});

test("while the chat lists are still loading nothing shows, so a returning user never sees a flash of setup", () => {
  const pending: GateInput = {
    ...FRESH,
    chats: { current: "pending", settled: false, anyChats: false },
  };
  const slowPeer: GateInput = {
    ...FRESH,
    chats: { current: "ready", settled: false, anyChats: false },
  };

  assert.deepEqual(gateDecision(pending), { kind: "wait" });
  assert.deepEqual(gateDecision(slowPeer), { kind: "wait" });
});

test("when this server's chat list failed nothing shows, because 'no chats' cannot be told from 'unknown'", () => {
  const failed: GateInput = {
    ...FRESH,
    chats: { current: "failed", settled: true, anyChats: false },
  };

  assert.deepEqual(gateDecision(failed), { kind: "wait" });
});

test("a device that finished stays hidden even on an empty server", () => {
  assert.deepEqual(gateDecision({ ...FRESH, record: { kind: "done" } }), { kind: "hidden" });
});

test("a device that is mid-flow resumes at its step while the server has no chats", () => {
  const input: GateInput = {
    record: { kind: "running", step: "agents" },
    chats: { current: "ready", settled: true, anyChats: false },
  };

  assert.deepEqual(gateDecision(input), { kind: "show", step: "agents" });
});

test("automatic setup left running is finished silently once a chat exists, so another device's chats never reopen it", () => {
  const input: GateInput = {
    record: { kind: "running", step: "agents", auto: true },
    chats: { current: "ready", settled: true, anyChats: true },
  };

  assert.deepEqual(gateDecision(input), { kind: "finish-silently" });
});

test("a run started by the user resumes even when chats exist, because they asked for it", () => {
  const input: GateInput = {
    record: { kind: "running", step: "agents", rerun: true },
    chats: { current: "ready", settled: true, anyChats: true },
  };

  assert.deepEqual(gateDecision(input), { kind: "show", step: "agents" });
});

test("a mid-flow device waits for the chat lists, since a chat there finishes automatic setup", () => {
  const input: GateInput = {
    record: { kind: "running", step: "project" },
    chats: { current: "pending", settled: false, anyChats: false },
  };

  assert.deepEqual(gateDecision(input), { kind: "wait" });
});

test("a failed chat list with nothing cached offers a resume instead of a blocking modal", () => {
  const input: GateInput = {
    record: { kind: "running", step: "agents", auto: true },
    chats: { current: "failed", settled: true, anyChats: false },
  };

  assert.deepEqual(gateDecision(input), { kind: "offer-resume", step: "agents" });
});

test("an unreadable record hides setup instead of guessing, so a blocked storage cannot trap a user in it", () => {
  assert.deepEqual(gateDecision({ ...FRESH, record: { kind: "unreadable" } }), { kind: "hidden" });
});

test("a chat already known finishes automatic setup even when this server's chat query failed on a refetch, so existing users are never blocked", () => {
  const input: GateInput = {
    record: { kind: "running", step: "agents", auto: true },
    chats: { current: "failed", settled: true, anyChats: true },
  };

  assert.deepEqual(gateDecision(input), { kind: "finish-silently" });
});

test("a chat already known finishes automatic setup while a peer query is still pending, so the modal never waits on it", () => {
  const input: GateInput = {
    record: { kind: "running", step: "agents", auto: true },
    chats: { current: "ready", settled: false, anyChats: true },
  };

  assert.deepEqual(gateDecision(input), { kind: "finish-silently" });
});

test("a fresh device that knows a chat finishes without waiting for the remaining queries", () => {
  const input: GateInput = {
    ...FRESH,
    chats: { current: "pending", settled: false, anyChats: true },
  };

  assert.deepEqual(gateDecision(input), { kind: "finish-silently" });
});

test("an explicit rerun still resumes when a chat is known and a query failed", () => {
  const input: GateInput = {
    record: { kind: "running", step: "agents", rerun: true },
    chats: { current: "failed", settled: true, anyChats: true },
  };

  assert.deepEqual(gateDecision(input), { kind: "show", step: "agents" });
});

test("a legacy running record on a server with chats is offered as a resume, not shown and not marked done", () => {
  const input: GateInput = {
    record: { kind: "running", step: "agents" },
    chats: { current: "ready", settled: true, anyChats: true },
  };

  assert.deepEqual(gateDecision(input), { kind: "offer-resume", step: "agents" });
});
