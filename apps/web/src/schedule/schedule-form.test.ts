import assert from "node:assert/strict";
import { test } from "node:test";

import { CHAT_ID, formFixture, PROJECT_ID, taskFixture } from "./schedule-fixture.ts";
import { emptyForm, formFromTask } from "./schedule-form.ts";
import { parseForm, toCreateBody, toUpdateBody } from "./schedule-form-parse.ts";

test("a new form starts in the device's zone on weekdays at nine", () => {
  const form = emptyForm("Asia/Tokyo");

  assert.equal(form.timeZone, "Asia/Tokyo");
  assert.equal(form.kind, "at_time");
  assert.equal(form.time, "09:00");
  assert.deepEqual(form.weekdays, [1, 2, 3, 4, 5]);
});

test("a filled form becomes the request the server expects, with default guards", () => {
  const parsed = parseForm(formFixture());

  assert.ok(parsed.ok);
  assert.deepEqual(parsed.draft.schedule, {
    kind: "at_time",
    time: "09:00",
    weekdays: [1, 2, 3, 4, 5],
  });
  assert.deepEqual(parsed.draft.target, {
    kind: "new_chat",
    project_id: PROJECT_ID,
    mode: "in_folder",
    harness: null,
    model: null,
    effort: null,
  });
  assert.equal(parsed.draft.catch_up_minutes, 60);
  assert.equal(parsed.draft.limit_guard_percent, 95);
});

test("a create body carries the client's task id, so a retry replays instead of duplicating", () => {
  const parsed = parseForm(formFixture({ enabled: false }));

  assert.ok(parsed.ok);

  const first = toCreateBody(parsed.draft, "id-1");
  const retry = toCreateBody(parsed.draft, "id-1");

  assert.deepEqual(first, retry);
  assert.equal(first.task_id, "id-1");
  assert.equal(first.enabled, false);
});

test("an update body carries the version the person saw, so a stale save is refused", () => {
  const parsed = parseForm(formFixture());

  assert.ok(parsed.ok);

  const body = toUpdateBody(parsed.draft, 7);

  assert.equal(body.expected_version, 7);
  assert.equal("task_id" in body, false);
  assert.equal("enabled" in body, false);
});

test("editing a task and saving unchanged sends the same plan back", () => {
  const task = taskFixture({
    schedule: { kind: "every", minutes: 120 },
    catch_up_minutes: 30,
    limit_guard_percent: 90,
  });
  const form = formFromTask(task);
  const parsed = parseForm(form);

  assert.equal(form.everyAmount, "2");
  assert.equal(form.everyUnit, "hours");
  assert.ok(parsed.ok);
  assert.deepEqual(parsed.draft.schedule, task.schedule);
  assert.deepEqual(parsed.draft.target, task.target);
  assert.equal(parsed.draft.catch_up_minutes, 30);
  assert.equal(parsed.draft.limit_guard_percent, 90);
});

test("editing a one-off or chat task shows its saved values", () => {
  const task = taskFixture({
    schedule: { kind: "once", at: "2026-10-27T14:20" },
    target: { kind: "chat", conversation_id: CHAT_ID },
    time_zone: "America/New_York",
  });
  const form = formFromTask(task);

  assert.equal(form.kind, "once");
  assert.equal(form.onceAt, "2026-10-27T14:20");
  assert.equal(form.targetKind, "chat");
  assert.equal(form.conversationId, CHAT_ID);
  assert.equal(form.timeZone, "America/New_York");
});

test("an acp agent travels with the form into the new-chat target and back", () => {
  const parsed = parseForm(formFixture({ harness: "acp", acpAgent: "hermes" }));

  assert.ok(parsed.ok);
  assert.ok(parsed.draft.target.kind === "new_chat");
  assert.equal(parsed.draft.target.acp_agent, "hermes");

  const form = formFromTask(taskFixture({ target: parsed.draft.target }));

  assert.equal(form.harness, "acp");
  assert.equal(form.acpAgent, "hermes");
});

test("a native agent leaves acp_agent off the target", () => {
  const parsed = parseForm(formFixture({ harness: "codex" }));

  assert.ok(parsed.ok);
  assert.equal("acp_agent" in parsed.draft.target, false);
});
