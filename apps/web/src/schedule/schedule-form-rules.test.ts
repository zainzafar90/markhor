import assert from "node:assert/strict";
import { test } from "node:test";

import { CHAT_ID, formFixture, PROJECT_ID } from "./schedule-fixture.ts";
import type { ScheduleForm } from "./schedule-form.ts";
import { parseForm } from "./schedule-form-parse.ts";

function errorsOf(form: ScheduleForm): Record<string, string> {
  const parsed = parseForm(form);

  assert.equal(parsed.ok, false);
  return parsed.ok ? {} : parsed.errors;
}

test("an empty name is refused, and 81 characters is one too many", () => {
  assert.ok(errorsOf(formFixture({ name: "   " }))["name"]);
  assert.ok(errorsOf(formFixture({ name: "a".repeat(81) }))["name"]);
  assert.ok(parseForm(formFixture({ name: "a".repeat(80) })).ok);
});

test("name length counts characters people see, not UTF-16 units", () => {
  assert.ok(parseForm(formFixture({ name: "🙂".repeat(80) })).ok);
});

test("a blank prompt is refused, and 20001 characters is too long", () => {
  assert.ok(errorsOf(formFixture({ prompt: " \n " }))["prompt"]);
  assert.ok(errorsOf(formFixture({ prompt: "x".repeat(20_001) }))["prompt"]);
  assert.ok(parseForm(formFixture({ prompt: "x".repeat(20_000) })).ok);
});

test("every-N under 15 minutes is refused, since the server would refuse it", () => {
  const every = { kind: "every", everyAmount: "10", everyUnit: "minutes" } as const;

  assert.match(errorsOf(formFixture(every))["every"] ?? "", /15/);
  assert.ok(parseForm(formFixture({ ...every, everyAmount: "15" })).ok);
});

test("every-N in hours is sent as minutes and checked against the week limit", () => {
  const parsed = parseForm(formFixture({ kind: "every", everyAmount: "2", everyUnit: "hours" }));

  assert.ok(parsed.ok);
  assert.deepEqual(parsed.draft.schedule, { kind: "every", minutes: 120 });
  assert.ok(
    errorsOf(formFixture({ kind: "every", everyAmount: "169", everyUnit: "hours" }))["every"],
  );
});

test("every-N rejects text and fractions instead of rounding them", () => {
  assert.ok(errorsOf(formFixture({ kind: "every", everyAmount: "abc" }))["every"]);
  assert.ok(
    errorsOf(formFixture({ kind: "every", everyAmount: "1.5", everyUnit: "hours" }))["every"],
  );
});

test("a time of day must be HH:MM on a real clock", () => {
  assert.ok(errorsOf(formFixture({ time: "25:00" }))["time"]);
  assert.ok(errorsOf(formFixture({ time: "9:00" }))["time"]);
  assert.ok(errorsOf(formFixture({ time: "" }))["time"]);
});

test("a one-off must be a real date and time", () => {
  assert.ok(errorsOf(formFixture({ kind: "once", onceAt: "2026-02-30T10:00" }))["once"]);
  assert.ok(errorsOf(formFixture({ kind: "once", onceAt: "" }))["once"]);

  const parsed = parseForm(formFixture({ kind: "once", onceAt: "2026-10-27T14:20" }));

  assert.ok(parsed.ok);
  assert.deepEqual(parsed.draft.schedule, { kind: "once", at: "2026-10-27T14:20" });
});

test("fields of a schedule kind that is not chosen are not checked", () => {
  assert.ok(parseForm(formFixture({ kind: "every", everyAmount: "30", time: "", onceAt: "" })).ok);
});

test("an unknown time zone is refused, since its wall times would be wrong", () => {
  assert.ok(errorsOf(formFixture({ timeZone: "Mars/Base" }))["timeZone"]);
  assert.ok(parseForm(formFixture({ timeZone: "UTC" })).ok);
});

test("a chat target needs a chat, and a new-chat target needs a project", () => {
  assert.ok(errorsOf(formFixture({ targetKind: "chat", conversationId: "" }))["target"]);
  assert.ok(errorsOf(formFixture({ projectId: "" }))["target"]);

  const parsed = parseForm(formFixture({ targetKind: "chat", conversationId: CHAT_ID }));

  assert.ok(parsed.ok);
  assert.deepEqual(parsed.draft.target, { kind: "chat", conversation_id: CHAT_ID });
});

test("optional agent settings send null when blank and trimmed text when set", () => {
  const parsed = parseForm(
    formFixture({ harness: "claude", model: " sonnet ", effort: "", mode: "worktree" }),
  );

  assert.ok(parsed.ok);
  assert.deepEqual(parsed.draft.target, {
    kind: "new_chat",
    project_id: PROJECT_ID,
    mode: "worktree",
    harness: "claude",
    model: "sonnet",
    effort: null,
  });
});

test("every problem is reported at once, so the person fixes them in one pass", () => {
  const errors = errorsOf(formFixture({ name: "", prompt: "", time: "99:99" }));

  assert.deepEqual(Object.keys(errors).toSorted(), ["name", "prompt", "time"]);
});
