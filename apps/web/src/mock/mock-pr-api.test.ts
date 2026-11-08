import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "./mock-api.ts";

const PROJECT = "01920000-0000-7000-8000-000000001001";

test("the 600-file PR lists 500 files and says it cut 100, with no error", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const reply = await api.getPrDetail(PROJECT, 5, false);

  assert.ok(reply.kind === "ok");
  assert.ok(reply.value.files.state === "ready");
  assert.equal(reply.value.files.data.files.length, 500);
  assert.deepEqual(reply.value.files.data.cut, { shown: 500, total: 600 });
});

test("pending checks settle after two reads so a poll can be watched", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const states: string[] = [];

  for (let read = 0; read < 3; read += 1) {
    const reply = await api.getPrChecks(PROJECT, 8, false);

    assert.ok(reply.kind === "ok" && reply.value.state === "ready");
    states.push(reply.value.data.summary);
  }

  assert.deepEqual(states, ["pending", "pending", "passing"]);
});

test("a patch asked at an old head is refused as pr_head_moved", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const reply = await api.getPrPatch(PROJECT, 12, { path: "src/share.ts", head: "f".repeat(40) });

  assert.ok(reply.kind === "rejected");
  assert.equal(reply.error.error, "pr_head_moved");
});

test("a failed conversation leaves the header, checks and files readable", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const reply = await api.getPrDetail(PROJECT, 9, false);

  assert.ok(reply.kind === "ok");
  assert.equal(reply.value.conversation.state, "failed");
  assert.equal(reply.value.checks.state, "ready");
  assert.equal(reply.value.files.state, "ready");
});

test("the rate-limited PR rejects the whole read with a reset time", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const reply = await api.getPrDetail(PROJECT, 13, false);

  assert.ok(reply.kind === "rejected");
  assert.equal(reply.error.error, "gh_rate_limited");
  assert.equal(reply.error.reset_at, "2026-10-26T09:15:00Z");
  assert.equal(reply.status, 429);
});
