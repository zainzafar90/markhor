import assert from "node:assert/strict";
import { test } from "node:test";

import { openViewGuarded, viewForAction } from "./shell-view-hotkeys.ts";

const workspace = { envKey: "env", summary: { project_id: "p1" } } as never;

test("archived needs no chat", () => {
  assert.deepEqual(viewForAction("view.archived", null), { kind: "archived" });
});

test("schedule and prs scope to the open chat", () => {
  assert.deepEqual(viewForAction("view.schedule", workspace), { kind: "schedule", envKey: "env" });
  assert.deepEqual(viewForAction("view.prs", workspace), {
    kind: "prs",
    envKey: "env",
    projectId: "p1",
  });
});

test("scoped views stay closed without a chat or project", () => {
  assert.equal(viewForAction("view.schedule", null), null);
  assert.equal(viewForAction("view.prs", { envKey: "env", summary: null }), null);
});

test("a view hotkey waits for the leave guard", async () => {
  const calls: string[] = [];
  const show = (): void => void calls.push("show");
  const close = (): void => void calls.push("close");
  const view = { kind: "archived" } as const;

  await openViewGuarded(view, show, close, async () => false);
  assert.deepEqual(calls, []);

  await openViewGuarded(view, show, close, async () => true);
  assert.deepEqual(calls, ["close", "show"]);
});
