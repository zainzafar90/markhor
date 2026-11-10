import assert from "node:assert/strict";
import { test } from "node:test";

import { orderByKeys, reorderKeys, rowCompare } from "./sidebar-sort.ts";
import { chat, env, NONE, NOW, ago, project } from "../conversations/sidebar-groups-fixture.ts";
import { sidebarGroups } from "../conversations/sidebar-groups.ts";

function ids(sort: "activity" | "created" | "name"): string[] {
  const p = project("1", ago(0));
  const chats = [
    { ...chat("0000b", p.project_id, ago(1_000)), title: "beta" },
    { ...chat("0000c", p.project_id, ago(3_000)), title: "Alpha 10" },
    { ...chat("0000a", p.project_id, ago(2_000)), title: "alpha 9" },
  ];
  const groups = sidebarGroups([env({ projects: [p], chats })], NONE, NOW, 10, rowCompare(sort));

  return groups.projects[0]?.active.map((row) => row.id) ?? [];
}

test("chats sort by activity, creation id or name", () => {
  assert.deepEqual(ids("activity"), ["0000b", "0000a", "0000c"]);
  assert.deepEqual(ids("created"), ["0000c", "0000b", "0000a"]);
  assert.deepEqual(ids("name"), ["0000a", "0000c", "0000b"]);
});

test("saved keys lead in saved order; new keys keep their place after", () => {
  const items = ["a", "b", "c", "d"].map((key) => ({ key }));

  assert.deepEqual(
    orderByKeys(items, ["c", "gone", "a"]).map((item) => item.key),
    ["c", "a", "b", "d"],
  );
  assert.deepEqual(orderByKeys(items, []), items);
});

test("reorderKeys moves before or after a target and ignores bad input", () => {
  const keys = ["a", "b", "c", "d"];

  assert.deepEqual(reorderKeys(keys, "d", "b", "before"), ["a", "d", "b", "c"]);
  assert.deepEqual(reorderKeys(keys, "a", "c", "after"), ["b", "c", "a", "d"]);
  assert.deepEqual(reorderKeys(keys, "a", "a", "after"), keys);
  assert.deepEqual(reorderKeys(keys, "x", "a", "after"), keys);
  assert.deepEqual(reorderKeys(keys, "a", "x", "after"), keys);
});
