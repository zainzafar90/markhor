import assert from "node:assert/strict";
import { test } from "node:test";

import { chatStatus, type StatusInput } from "./chat-status.ts";

const BASE: StatusInput = { status: "idle", attention: null, unread: false };

test("running is working and queued is queued", () => {
  assert.equal(chatStatus({ ...BASE, status: "running" }), "working");
  assert.equal(chatStatus({ ...BASE, status: "queued" }), "queued");
});

test("a chat that needs attention needs you, even when idle", () => {
  assert.equal(
    chatStatus({ ...BASE, status: "needs_attention", attention: "approval" }),
    "needs_you",
  );
  assert.equal(chatStatus({ ...BASE, attention: "question" }), "needs_you");
});

test("idle and unread is done unless the last run failed or was stopped", () => {
  assert.equal(chatStatus({ ...BASE, unread: true }), "done");
  assert.equal(chatStatus({ ...BASE, unread: true, outcome: "completed" }), "done");
  assert.equal(chatStatus({ ...BASE, unread: true, outcome: "failed" }), "failed");
  assert.equal(chatStatus({ ...BASE, unread: true, outcome: "interrupted" }), "stopped");
});

test("idle and read is idle whatever the last outcome was", () => {
  assert.equal(chatStatus({ ...BASE, outcome: "failed" }), "idle");
});

test("a paused queue after a failed run is failed, otherwise stopped", () => {
  assert.equal(chatStatus({ ...BASE, status: "paused", outcome: "failed" }), "failed");
  assert.equal(chatStatus({ ...BASE, status: "paused", outcome: "interrupted" }), "stopped");
  assert.equal(chatStatus({ ...BASE, status: "paused", outcome: "completed" }), "stopped");
  assert.equal(chatStatus({ ...BASE, status: "paused" }), "stopped");
});

test("working and needs you win over an old failed outcome", () => {
  assert.equal(chatStatus({ ...BASE, status: "running", outcome: "failed" }), "working");
  assert.equal(
    chatStatus({ ...BASE, status: "needs_attention", attention: "approval", outcome: "failed" }),
    "needs_you",
  );
});

test("a paused queue is stopped and a failed creation is failed", () => {
  assert.equal(chatStatus({ ...BASE, status: "paused" }), "stopped");
  assert.equal(chatStatus({ ...BASE, status: "failed" }), "failed");
  assert.equal(chatStatus({ ...BASE, status: "creating" }), "queued");
});

test("a status from a newer server reads as idle, but a waiting ask still shows", () => {
  assert.equal(chatStatus({ ...BASE, status: "unknown" }), "idle");
  assert.equal(chatStatus({ ...BASE, status: "unknown", attention: "unknown" }), "needs_you");
});
