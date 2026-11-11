import assert from "node:assert/strict";
import { test } from "node:test";

import type { SidebarItem } from "../../conversations/sidebar-items.ts";
import { parseProjectOrder } from "../sidebar-project-order.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import {
  chatRuns,
  MAX_CHAT_ORDER,
  moveChatOrder,
  neighbourMap,
  parseChatOrder,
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
const live = new Set(["a", "b", "c", "d"]);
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

test("move up and down inside a run", () => {
  assert.deepEqual(moveChatOrder([], ["a", "b", "c"], "c", "b", "before", live), ["a", "c", "b"]);
  assert.deepEqual(moveChatOrder([], ["a", "b", "c"], "a", "b", "after", live), ["b", "a", "c"]);
});

test("moves at the edges and onto itself change nothing", () => {
  assert.deepEqual(moveChatOrder([], ["a", "b"], "a", "a", "before", live), ["a", "b"]);
  assert.deepEqual(moveChatOrder([], ["a", "b"], "a", "b", "before", live), ["a", "b"]);
  assert.deepEqual(moveChatOrder([], ["a", "b"], "b", "a", "after", live), ["a", "b"]);
});

test("a move keeps saved ids that are not loaded, in order", () => {
  const next = moveChatOrder(["d", "gone", "a"], ["a", "b"], "b", "a", "before", live);

  assert.deepEqual(next, ["b", "a", "d", "gone"]);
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
  assert.deepEqual(neighbourMap(runs).get("b"), { up: "a", down: null });
  assert.deepEqual(neighbourMap(runs).get("c"), { up: null, down: null });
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

const ids = (count: number, prefix: string) =>
  Array.from({ length: count }, (_, index) => `${prefix}${index}`);

test("a move at row 600 sticks and nothing is cut", () => {
  const run = ids(600, "c");
  const next = moveChatOrder(run, run, "c599", "c598", "before", new Set(run));

  assert.equal(next.length, 600);
  assert.equal(next[598], "c599");
  assert.deepEqual(parseChatOrder(JSON.stringify(next)), next);
});

test("past the bound only unloaded ids drop, never the moved one", () => {
  const gone = ids(MAX_CHAT_ORDER, "g");
  const run = ["a", "b"];
  const next = moveChatOrder([...run, ...gone], run, "b", "a", "before", new Set(run));

  assert.equal(next.length, MAX_CHAT_ORDER);
  assert.deepEqual(next.slice(0, 2), ["b", "a"]);
  assert.equal(next.at(-1), `g${MAX_CHAT_ORDER - 3}`);
});

test("loaded ids are never dropped for the bound", () => {
  const run = ids(MAX_CHAT_ORDER + 10, "c");
  const next = moveChatOrder(run, run, "c0", "c1", "after", new Set(run));

  assert.equal(next.length, run.length);
});

test("missing order is quiet and invalid order is reported", () => {
  const warnings: unknown[][] = [];
  const original = console.warn;

  console.warn = (...args: unknown[]) => void warnings.push(args);

  try {
    assert.deepEqual(parseChatOrder(null), []);
    assert.equal(warnings.length, 0);
    assert.deepEqual(parseChatOrder("{oops"), []);
    assert.deepEqual(parseChatOrder('{"a":1}'), []);
    assert.equal(warnings.length, 2);
  } finally {
    console.warn = original;
  }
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
