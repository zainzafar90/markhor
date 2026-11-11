import assert from "node:assert/strict";
import { test } from "node:test";

import { findEmptyChat, type EmptyCandidate } from "./reusable-empty-chat.ts";
import type { CreationRequest } from "./use-conversation-creator.ts";

const request: CreationRequest = {
  envKey: "e1",
  projectId: "p1",
  harness: "claude",
  mode: null,
};

const idle = { status: "idle", output_seq: 0, archived: false };

function candidate(over: Partial<EmptyCandidate> = {}): EmptyCandidate {
  return { id: "c1", request, creating: false, failed: false, sent: false, summary: idle, ...over };
}

test("reuses an untouched chat in the same place", () => {
  assert.equal(findEmptyChat(request, [candidate()]), "c1");
});

test("reuses a chat still being created", () => {
  assert.equal(findEmptyChat(request, [candidate({ creating: true, summary: null })]), "c1");
});

test("different project is not reused", () => {
  assert.equal(findEmptyChat({ ...request, projectId: "p2" }, [candidate()]), null);
});

test("different harness is not reused", () => {
  assert.equal(findEmptyChat({ ...request, harness: "codex" }, [candidate()]), null);
});

test("worktree request never reuses an in-repo chat", () => {
  assert.equal(findEmptyChat({ ...request, mode: "worktree", branch: "b" }, [candidate()]), null);
});

test("chats with messages are not reused", () => {
  assert.equal(findEmptyChat(request, [candidate({ sent: true })]), null);
  assert.equal(findEmptyChat(request, [candidate({ summary: { ...idle, output_seq: 4 } })]), null);
  assert.equal(
    findEmptyChat(request, [candidate({ summary: { ...idle, status: "running" } })]),
    null,
  );
});

test("failed creation is not reused", () => {
  assert.equal(findEmptyChat(request, [candidate({ failed: true, summary: null })]), null);
});

test("a chat gone from the list is not reused", () => {
  assert.equal(findEmptyChat(request, [candidate({ summary: null })]), null);
});
