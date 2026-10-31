import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { monogram, PROJECT_COLORS, projectColor } from "../card/deck-project-colors.ts";
import { nextUp } from "../card/deck-next-up.ts";
import { moveBefore, moveBy } from "./deck-slot-order.ts";
import { parseSlots } from "./deck-slots-store.ts";

function row(id: string, over: Partial<ChatRow>): ChatRow {
  return {
    id,
    title: id,
    status: "idle",
    attention: null,
    lastActivityAt: "2026-10-29T10:00:00Z",
    known: true,
    unread: false,
    envKey: "mac",
    projectId: null,
    projectName: null,
    worktree: null,
    branch: null,
    pr: null,
    harness: null,
    pinned: false,
    snoozed: false,
    ...over,
  };
}

test("next up: oldest needs-you first, then done and unread, skipping the open chat", () => {
  const rows = [
    row("done", { unread: true, lastActivityAt: "2026-10-29T01:00:00Z" }),
    row("late", { attention: "question", lastActivityAt: "2026-10-29T09:00:00Z" }),
    row("early", { attention: "approval", lastActivityAt: "2026-10-29T08:00:00Z" }),
  ];

  assert.equal(nextUp(rows, null)?.id, "early");
  assert.equal(nextUp(rows, "early")?.id, "late");
  assert.equal(nextUp(rows.slice(0, 1), null)?.id, "done");
  assert.equal(nextUp([row("quiet", {})], null), null);
});

test("slot order moves by drop and by key", () => {
  assert.deepEqual(moveBefore(["a", "b", "c"], "c", "a"), ["c", "a", "b"]);
  assert.deepEqual(moveBefore(["a", "b", "c"], "a", "c"), ["b", "a", "c"]);
  assert.deepEqual(moveBefore(["a", "b"], "a", "x"), ["a", "b"]);
  assert.deepEqual(moveBy(["a", "b", "c"], "b", -1), ["b", "a", "c"]);
  assert.deepEqual(moveBy(["a", "b", "c"], "c", 1), ["a", "b", "c"]);
});

test("saved slots read back only as a list of strings", () => {
  assert.deepEqual(parseSlots('["a:1","b:2"]'), ["a:1", "b:2"]);
  assert.deepEqual(parseSlots('["a",3]'), ["a"]);
  assert.deepEqual(parseSlots("{}"), []);
  assert.deepEqual(parseSlots("nope"), []);
  assert.deepEqual(parseSlots(null), []);
});

test("a project keeps its colour and the monogram is two letters", () => {
  assert.equal(projectColor("p-1"), projectColor("p-1"));
  assert.ok(PROJECT_COLORS.includes(projectColor("anything")));
  assert.equal(monogram("markhor"), "MA");
  assert.equal(monogram("my cool-app"), "MC");
  assert.equal(monogram(null), "··");
});
