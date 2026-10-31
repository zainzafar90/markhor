import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "../../mock/mock-api.ts";

const PROJECT = "01920000-0000-7000-8000-000000001001";
const BUSY = 12;
const HEAD = "c".repeat(40);

test("converting to draft shows the PR as a draft on the next read, so Ready is offered", async () => {
  const api = createMockApi({ stepDelayMs: 0 });

  await api.writePr(PROJECT, { number: BUSY, head: HEAD, write: { kind: "ready", ready: false } });

  const detail = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(detail.kind === "ok");
  assert.equal(detail.value.header.state, "draft");
});

test("closing then reopening a PR walks it through closed and back to open", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const states: string[] = [];

  for (const open of [false, true]) {
    await api.writePr(PROJECT, { number: BUSY, head: HEAD, write: { kind: "open", open } });

    const detail = await api.getPrDetail(PROJECT, BUSY, false);

    assert.ok(detail.kind === "ok");
    states.push(detail.value.header.state);
  }

  assert.deepEqual(states, ["closed", "open"]);
});

test("re-running failed checks leaves them pending, never failing", async () => {
  const api = createMockApi({ stepDelayMs: 0 });

  await api.writePr(PROJECT, { number: BUSY, head: HEAD, write: { kind: "rerun" } });

  const checks = await api.getPrChecks(PROJECT, BUSY, false);

  assert.ok(checks.kind === "ok" && checks.value.state === "ready");
  assert.ok(checks.value.data.checks.every((check) => check.state !== "failing"));
});

test("an edit changes only the title and keeps the description", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const before = await api.getPrDetail(PROJECT, BUSY, false);

  await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "edit", title: "New title", body: null },
  });

  const after = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(before.kind === "ok" && after.kind === "ok");
  assert.equal(after.value.header.title, "New title");
  assert.equal(after.value.header.body, before.value.header.body);
});
