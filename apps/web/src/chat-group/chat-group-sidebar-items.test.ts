import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatGroupView } from "../contract/conversation/chat-group-contract.ts";
import {
  ago,
  chat,
  env,
  NONE,
  NOW,
  OPEN,
  project,
} from "../conversations/sidebar-groups-fixture.ts";
import { sidebarGroups } from "../conversations/sidebar-groups.ts";
import { itemChatIds, sidebarItems, type SidebarItem } from "../conversations/sidebar-items.ts";
import { foldGroupItems, groupFoldKey } from "./chat-group-sidebar-items.ts";

const GROUP = "01920000-0000-7000-8000-00000000f001";

function group(ids: string[]): ChatGroupView {
  return {
    group_id: GROUP,
    title: "Fix the flaky login test.",
    placement: "worktree",
    project_id: null,
    created_at: "2026-10-26T10:00:00Z",
    members: ids.map((id, position) => ({
      position,
      conversation_id: id,
      command_id: `01920000-0000-7000-8000-00000000a00${position}`,
      label: `Agent ${position}`,
      harness: "claude",
      model: null,
      effort: null,
      state: "started",
      failure: null,
      worktree_id: null,
    })),
  };
}

function baseItems(ids: string[]): SidebarItem[] {
  const chats = ids.map((id, index) => chat(id, null, ago(1_000 * (index + 1))));
  const groups = sidebarGroups([env({ chats })], NONE, NOW, 10);

  return sidebarItems(groups, OPEN);
}

function kinds(items: readonly SidebarItem[]): string[] {
  return items.map((item) => (item.kind === "row" ? `row:${item.row.id}` : item.kind));
}

const BY_ENV = (members: ChatGroupView): ReadonlyMap<string, readonly ChatGroupView[]> =>
  new Map([["vps", [members]]]);

test("a group's chats fold into one row, so the sidebar shows one line for the comparison", () => {
  const items = foldGroupItems(
    baseItems(["a", "b", "c", "solo"]),
    BY_ENV(group(["a", "b", "c"])),
    new Set(),
  );

  assert.deepEqual(kinds(items), ["heading", "heading", "group", "row:solo"]);
});

test("the group row counts its chats and carries the prompt as its title", () => {
  const items = foldGroupItems(
    baseItems(["a", "b", "c"]),
    BY_ENV(group(["a", "b", "c"])),
    new Set(),
  );
  const row = items.find((item) => item.kind === "group");

  assert.ok(row?.kind === "group");
  assert.equal(row.count, 3);
  assert.equal(row.group.title, "Fix the flaky login test.");
  assert.equal(row.open, false);
});

test("the group row tells how many chats run and whether one needs you, so a fold hides nothing", () => {
  const base = baseItems(["a", "b", "c"]).map((item): SidebarItem =>
    item.kind === "row" && item.row.id === "b"
      ? { ...item, row: { ...item.row, status: "running" } }
      : item,
  );
  const row = foldGroupItems(base, BY_ENV(group(["a", "b", "c"])), new Set()).find(
    (item) => item.kind === "group",
  );

  assert.ok(row?.kind === "group");
  assert.equal(row.running, 1);
  assert.equal(row.needsYou, false);
});

test("an open group lists its chats under it in member order", () => {
  const open = new Set([groupFoldKey(GROUP)]);
  const items = foldGroupItems(baseItems(["a", "b", "c"]), BY_ENV(group(["c", "a", "b"])), open);

  assert.deepEqual(kinds(items).slice(2), ["group", "row:c", "row:a", "row:b"]);
  assert.ok(items.filter((item) => item.kind === "row").every((item) => item.inGroup === true));
});

test("a group with one chat showing renders as a plain chat, since one chat is not a comparison", () => {
  const items = foldGroupItems(baseItems(["a", "b"]), BY_ENV(group(["a", "gone"])), new Set());

  assert.deepEqual(kinds(items), ["heading", "heading", "row:a", "row:b"]);
});

test("a group of another server does not take this server's chat of the same id", () => {
  const other = new Map([["mac", [group(["a", "b"])]]]);
  const items = foldGroupItems(baseItems(["a", "b"]), other, new Set());

  assert.deepEqual(kinds(items), ["heading", "heading", "row:a", "row:b"]);
});

test("a folded group takes the place of its first chat, so the list does not jump", () => {
  const items = foldGroupItems(
    baseItems(["x", "a", "y", "b"]),
    BY_ENV(group(["a", "b"])),
    new Set(),
  );

  assert.deepEqual(kinds(items).slice(2), ["row:x", "group", "row:y"]);
});

test("a group inside a project nests like the chats it holds", () => {
  const p = project("1", ago(0));
  const chats = [chat("a", p.project_id, ago(1_000)), chat("b", p.project_id, ago(2_000))];
  const base = sidebarItems(sidebarGroups([env({ projects: [p], chats })], NONE, NOW, 10), OPEN);
  const items = foldGroupItems(base, BY_ENV(group(["a", "b"])), new Set());
  const row = items.find((item) => item.kind === "group");

  assert.ok(row?.kind === "group");
  assert.equal(row.nested, true);
});

test("keyboard walking skips a folded group's chats and visits an open group's", () => {
  const folded = foldGroupItems(
    baseItems(["a", "b", "solo"]),
    BY_ENV(group(["a", "b"])),
    new Set(),
  );
  const open = foldGroupItems(
    baseItems(["a", "b", "solo"]),
    BY_ENV(group(["a", "b"])),
    new Set([groupFoldKey(GROUP)]),
  );

  assert.deepEqual(itemChatIds(folded), ["solo"]);
  assert.deepEqual(itemChatIds(open), ["a", "b", "solo"]);
});
