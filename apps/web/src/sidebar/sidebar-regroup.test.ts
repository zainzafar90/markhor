import assert from "node:assert/strict";
import { test } from "node:test";

import {
  chat,
  env,
  NONE,
  NOW,
  OLD,
  OPEN,
  ago,
  project,
} from "../conversations/sidebar-groups-fixture.ts";
import { sidebarGroups } from "../conversations/sidebar-groups.ts";
import { SETTLED_AFTER_MS } from "../conversations/sidebar-rows.ts";
import { regroupedItems } from "./sidebar-regroup.ts";
import type { ShelveRule } from "./shelve/shelve-rule.ts";
import { rowCompare } from "./sidebar-sort.ts";

function items(grouping: "status" | "flat") {
  const p = project("1", ago(0));
  const chats = [
    chat("idle", p.project_id, ago(1_000)),
    { ...chat("busy", p.project_id, ago(2_000)), status: "running" as const },
    { ...chat("ask", null, ago(3_000)), attention: "approval" as const },
    { ...chat("old", p.project_id, OLD) },
    {
      ...chat("pin", p.project_id, ago(4_000)),
      marks: { seen_seq: 0, pinned: true, snooze: null },
    },
  ];
  const compare = rowCompare("activity");
  const groups = sidebarGroups([env({ projects: [p], chats })], NONE, NOW, 1, compare);

  return regroupedItems(groups, OPEN, grouping, NOW, compare, THREE_DAYS);
}

const THREE_DAYS: ShelveRule = { afterMs: SETTLED_AFTER_MS, keepOpenPrs: true, kept: new Set() };

const shape = (list: ReturnType<typeof items>): string[] =>
  list.map((item) =>
    item.kind === "row" ? item.row.id : `${item.kind}:${"section" in item ? item.section : ""}`,
  );

test("status grouping sections chats and keeps pinned first", () => {
  assert.deepEqual(shape(items("status")), [
    "heading:pinned",
    "pin",
    "heading:needs-you",
    "ask",
    "heading:running",
    "busy",
    "heading:idle",
    "idle",
    "settled:chats",
  ]);
});

test("flat grouping is one chats list across projects", () => {
  assert.deepEqual(shape(items("flat")), [
    "heading:pinned",
    "pin",
    "heading:chats",
    "idle",
    "busy",
    "ask",
    "settled:chats",
  ]);
});
