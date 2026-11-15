import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import {
  allGroupRows,
  bulkTargets,
  chatSelection,
  heldRows,
  selectionCount,
  toggledKey,
} from "./chat-selection.ts";

function row(id: string, over: Partial<ChatRow>): ChatRow {
  return { id, known: true, pinned: false, ...over } as ChatRow;
}

test("toggling adds then removes, leaving the old set alone", () => {
  const empty = new Set<string>();
  const one = toggledKey(empty, "a");

  assert.deepEqual([...one], ["a"]);
  assert.equal(empty.size, 0);
  assert.equal(toggledKey(one, "a").size, 0);
});

test("pin takes unpinned chats, unpin takes pinned, archive takes all known", () => {
  const rows = [row("a", {}), row("b", { pinned: true }), row("c", { known: false })];

  assert.deepEqual(
    bulkTargets(rows, "pin").map((item) => item.id),
    ["a"],
  );
  assert.deepEqual(
    bulkTargets(rows, "unpin").map((item) => item.id),
    ["b"],
  );
  assert.deepEqual(
    bulkTargets(rows, "archive").map((item) => item.id),
    ["a", "b"],
  );
});

test("the store notifies and can drop keys", () => {
  let calls = 0;
  const stop = chatSelection.subscribe(() => (calls += 1));

  chatSelection.toggle("a");
  chatSelection.toggle("b");
  chatSelection.drop(["a"]);
  assert.deepEqual([...chatSelection.get()], ["b"]);
  chatSelection.clear();
  stop();
  assert.equal(calls, 4);
});

test("held chats are found in every group, folded or not", () => {
  const section = (...ids: string[]) => ({
    active: ids.map((id) => row(id, { envKey: "e" })),
    shelved: [],
    snoozed: [],
  });
  const groups = {
    pinned: section("p"),
    projects: [{ ...section("a", "b"), key: "k" }],
    hiddenRows: [],
    chats: section("c"),
    elsewhere: { active: [row("x", { envKey: "e" })], snoozed: [] },
  } as unknown as Parameters<typeof allGroupRows>[0];
  const held = new Set(["e\nb", "e\nx", "e\np", "e\ngone"]);

  assert.deepEqual(
    heldRows(allGroupRows(groups), held).map((item) => item.id),
    ["p", "b", "x"],
  );
});

test("hidden project rows are held and counted; unknown keys are missing", () => {
  const groups = {
    pinned: { active: [], shelved: [], snoozed: [] },
    projects: [],
    hiddenRows: [row("h", { envKey: "e" })],
    chats: { active: [], shelved: [], snoozed: [] },
    elsewhere: { active: [], snoozed: [] },
  } as unknown as Parameters<typeof allGroupRows>[0];
  const held = new Set(["e\nh", "e\ngone"]);
  const rows = heldRows(allGroupRows(groups), held);

  assert.deepEqual(
    rows.map((item) => item.id),
    ["h"],
  );
  assert.deepEqual(selectionCount(rows, held), { found: 1, missing: 1 });
});
