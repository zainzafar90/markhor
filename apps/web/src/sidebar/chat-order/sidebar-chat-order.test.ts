import assert from "node:assert/strict";
import { test } from "node:test";

import type { SidebarItem } from "../../conversations/sidebar-items.ts";
import { parseProjectOrder } from "../sidebar-project-order.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import {
  chatRuns,
  chatScopes,
  neighbourMap,
  rankedIds,
  withChatOrder,
} from "./sidebar-chat-order.ts";

const row = (id: string, known = true) => ({ id, known }) as ChatRow;
const member = (id: string): SidebarItem => ({ ...item(id), inGroup: true }) as SidebarItem;
const item = (id: string, known = true, under = false): SidebarItem =>
  ({
    kind: "row",
    key: id,
    row: row(id, known),
    nested: false,
    agentChild: under ? { parentTitle: null, under } : undefined,
  }) as SidebarItem;
const heading = { kind: "heading", key: "h", section: "chats", count: 0 } as SidebarItem;
const base = (left: ChatRow, right: ChatRow) =>
  Number(left.known) - Number(right.known) || left.id.localeCompare(right.id);

test("saved order leads, new chats go last in base order", () => {
  const sorted = ["d", "c", "b", "a"]
    .map((id) => row(id))
    .toSorted(withChatOrder(base, ["c", "a"]));

  assert.deepEqual(
    sorted.map((chat) => chat.id),
    ["c", "a", "b", "d"],
  );
});

test("stale ids are ignored and pending chats stay first", () => {
  const compare = withChatOrder(base, ["gone", "b"]);
  const sorted = [row("a"), row("b"), row("z", false)].toSorted(compare);

  assert.deepEqual(
    sorted.map((chat) => chat.id),
    ["z", "b", "a"],
  );
  assert.equal(withChatOrder(base, []), base);
});

test("runs break at headings, pending rows and skip agent children", () => {
  const runs = chatRuns([
    item("a"),
    item("x", true, true),
    item("b"),
    heading,
    item("c"),
    item("p", false),
  ]);

  assert.deepEqual(runs, [["a", "b"], ["c"]]);
  const scopes = new Map([
    ["b", "s"],
    ["c", "s"],
  ]);

  assert.deepEqual(neighbourMap(runs, scopes).get("b"), { up: "a", down: null, scope: "s" });
  assert.deepEqual(neighbourMap(runs, scopes).get("c"), { up: null, down: null, scope: "s" });
});

test("group members get no move run", () => {
  const runs = chatRuns([item("a"), member("m"), member("n"), item("b")]);

  assert.deepEqual(runs, [["a", "b"]]);
});

test("bad stored data reads as no order", () => {
  assert.deepEqual(parseProjectOrder("{nope"), []);
  assert.deepEqual(parseProjectOrder('[1,"a"]'), []);
  assert.deepEqual(parseProjectOrder('["a","b"]'), ["a", "b"]);
});

const chat = (conversation_id: string, order?: number) => ({
  conversation_id,
  marks: order === undefined ? {} : { order },
});

test("rankedIds lists server-ranked chats by rank and skips the rest", () => {
  assert.deepEqual(rankedIds([chat("a", 30), chat("b"), chat("c", 10), chat("d", 20)]), [
    "c",
    "d",
    "a",
  ]);
  assert.deepEqual(rankedIds([chat("a")]), []);
});

const inProject = (id: string, envKey: string, projectId: string | null): SidebarItem =>
  ({
    kind: "row",
    key: id,
    row: { ...row(id), envKey, projectId },
    nested: false,
  }) as SidebarItem;

test("runs and neighbours never cross a project or server", () => {
  const items = [
    inProject("a", "e1", "p1"),
    inProject("b", "e1", "p2"),
    inProject("c", "e2", "p2"),
    inProject("d", "e2", "p2"),
    inProject("n", "e2", null),
  ];
  const runs = chatRuns(items);
  const near = neighbourMap(runs, chatScopes(items));

  assert.deepEqual(runs, [["a"], ["b"], ["c", "d"], ["n"]]);
  assert.deepEqual(near.get("b")?.up, null);
  assert.equal(near.get("c")?.down, "d");
  assert.notEqual(near.get("b")?.scope, near.get("c")?.scope);
  assert.notEqual(near.get("d")?.scope, near.get("n")?.scope);
});
