import assert from "node:assert/strict";
import { test } from "node:test";

import {
  chat,
  env,
  NONE,
  NOW,
  OPEN,
  ago,
  project,
} from "../../conversations/sidebar-groups-fixture.ts";
import { sidebarGroups } from "../../conversations/sidebar-groups.ts";
import { sidebarItems } from "../../conversations/sidebar-items.ts";
import { rowCompare } from "../sidebar-sort.ts";
import { withWorkingShelf } from "./working-shelf.ts";

const compare = rowCompare("activity");
const p = project("1", ago(0));
const pinned = { seen_seq: 0, pinned: true, snooze: null };
const chats = [
  chat("idle", p.project_id, ago(1_000)),
  { ...chat("busy", p.project_id, ago(2_000)), status: "running" as const },
  { ...chat("loose", null, ago(500)), status: "queued" as const },
  { ...chat("pinbusy", p.project_id, ago(900)), status: "running" as const, marks: pinned },
  {
    ...chat("ask", p.project_id, ago(3_000)),
    status: "running" as const,
    attention: "approval" as const,
  },
];

function shape(): string[] {
  const groups = sidebarGroups([env({ projects: [p], chats })], NONE, NOW, 5, compare);
  const build = (view: typeof groups) => sidebarItems(view, OPEN);

  return withWorkingShelf(groups, OPEN, compare, build).map((item) =>
    item.kind === "row" ? item.row.id : `${item.kind}:${"section" in item ? item.section : ""}`,
  );
}

test("running chats move to a shelf under pinned, newest first", () => {
  const list = shape();

  assert.deepEqual(list.slice(0, 5), [
    "heading:pinned",
    "pinbusy",
    "heading:working",
    "loose",
    "busy",
  ]);
  assert.equal(list.filter((id) => id === "busy").length, 1);
});

test("a chat that needs you stays in its project", () => {
  assert.ok(shape().includes("ask"));
});

test("no running chats, no shelf", () => {
  const idle = [chat("idle", p.project_id, ago(1_000))];
  const groups = sidebarGroups([env({ projects: [p], chats: idle })], NONE, NOW, 5, compare);
  const build = (view: typeof groups) => sidebarItems(view, OPEN);

  assert.equal(
    withWorkingShelf(groups, OPEN, compare, build).some((item) => item.key === "heading:working"),
    false,
  );
});
