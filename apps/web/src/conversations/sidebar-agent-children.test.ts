import assert from "node:assert/strict";
import { test } from "node:test";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { ago, chat, env, NONE, NOW, OPEN, project } from "./sidebar-groups-fixture.ts";
import { sidebarGroups } from "./sidebar-groups.ts";
import { agentChildHint, nestAgentChats } from "./sidebar-agent-children.ts";
import { sidebarItems, type SidebarItem } from "./sidebar-items.ts";

const PROJECT = project("1", ago(1_000));

function itemsOf(chats: ConversationSummary[]): SidebarItem[] {
  const groups = sidebarGroups([env({ projects: [PROJECT], chats })], NONE, NOW, 10);

  return sidebarItems(groups, OPEN);
}

function plain(id: string, at: number): ConversationSummary {
  return chat(id, PROJECT.project_id, ago(at));
}

function started(id: string, by: string, at: number): ConversationSummary {
  return { ...plain(id, at), started_by: by };
}

function rowIds(items: readonly SidebarItem[]): string[] {
  return items.flatMap((item) => (item.kind === "row" ? [item.row.id] : []));
}

function hintOf(items: readonly SidebarItem[], id: string) {
  const found = items.find((item) => item.kind === "row" && item.row.id === id);

  return found?.kind === "row" ? found.agentChild : undefined;
}

test("a child chat sits right under its parent, so the thread reads as one", () => {
  const items = nestAgentChats(
    itemsOf([plain("parent", 3_000), plain("other", 2_000), started("child", "parent", 1_000)]),
  );

  assert.deepEqual(rowIds(items), ["other", "parent", "child"]);
  assert.deepEqual(hintOf(items, "child"), { parentTitle: "parent", under: true });
});

test("several children keep their list order under one parent", () => {
  const items = nestAgentChats(
    itemsOf([
      plain("parent", 9_000),
      started("c1", "parent", 3_000),
      started("c2", "parent", 2_000),
    ]),
  );

  assert.deepEqual(rowIds(items), ["parent", "c2", "c1"]);
});

test("a child whose parent is not listed stays a normal row with a generic hint", () => {
  const items = nestAgentChats(itemsOf([started("child", "gone", 1_000), plain("other", 2_000)]));

  assert.deepEqual(rowIds(items), ["child", "other"]);
  assert.deepEqual(hintOf(items, "child"), { parentTitle: null, under: false });
});

test("a child in another section keeps its place and names the parent", () => {
  const pinned = {
    ...chat("parent", null, ago(3_000)),
    marks: { seen_seq: 0, pinned: true, snooze: null },
  };
  const items = nestAgentChats(itemsOf([pinned, started("child", "parent", 1_000)]));

  assert.deepEqual(hintOf(items, "child"), { parentTitle: "parent", under: false });
});

test("a chat that is its own parent does not vanish", () => {
  const items = nestAgentChats(itemsOf([started("loop", "loop", 1_000)]));

  assert.deepEqual(rowIds(items), ["loop"]);
});

test("two chats pointing at each other both stay listed", () => {
  const items = nestAgentChats(itemsOf([started("a", "b", 2_000), started("b", "a", 1_000)]));

  assert.deepEqual(rowIds(items).toSorted(), ["a", "b"]);
});

test("the hint names the parent, or says an agent when it is not listed", () => {
  assert.equal(agentChildHint("Flaky queue test"), "started by Flaky queue test");
  assert.equal(agentChildHint(null), "started by an agent");
});

test("chats nobody agent-started pass through untouched", () => {
  const input = itemsOf([plain("a", 1_000)]);

  assert.deepEqual(nestAgentChats(input), input);
});
