import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "./shortcut-actions.ts";
import { rebound } from "./shortcut-fixture.ts";
import type { CollisionEnv } from "./shortcut-collision.ts";
import { filterRows, groupRows, shortcutRows } from "./shortcut-rows.ts";

const TAB: CollisionEnv = { platform: "mac", desktopApp: false };
const APP: CollisionEnv = { platform: "mac", desktopApp: true };

function rowsOf(env = TAB) {
  return shortcutRows(defaultBindings(env.platform), env);
}

test("every action is a row with the keys it shows", () => {
  const find = rowsOf().find((row) => row.action.id === "find.chat");

  assert.equal(find?.keys, "⌘F");
  assert.equal(find?.changed, false);
});

test("a rebound action is marked changed so the page offers Reset", () => {
  const rows = shortcutRows(rebound("mac", "find.chat", "Mod+G"), TAB);
  const find = rows.find((row) => row.action.id === "find.chat");

  assert.equal(find?.changed, true);
  assert.equal(find?.keys, "⌘G");
});

test("an unassigned action shows no keys and counts as changed", () => {
  const rows = shortcutRows(rebound("mac", "find.chat", null), TAB);
  const find = rows.find((row) => row.action.id === "find.chat");

  assert.equal(find?.keys, "");
  assert.equal(find?.changed, true);
});

test("a key a browser tab may take first is marked app only, in a tab but not in the app", () => {
  const inTab = rowsOf(TAB).find((row) => row.action.id === "chat.new");
  const inApp = rowsOf(APP).find((row) => row.action.id === "chat.new");

  assert.equal(inTab?.appOnly, true);
  assert.equal(inApp?.appOnly, false);
});

test("a key no browser takes is not marked", () => {
  assert.equal(rowsOf(TAB).find((row) => row.action.id === "find.chat")?.appOnly, false);
});

test("groups come in the order of the list and hold only their own actions", () => {
  const groups = groupRows(rowsOf());

  assert.deepEqual(
    groups.map((group) => group.group),
    ["Chats", "Composer", "Search", "Panels", "Voice", "Desktop app"],
  );
  assert.deepEqual(
    groups.find((group) => group.group === "Voice")?.rows.map((row) => row.action.id),
    ["dictation.hold", "voice.mode"],
  );
});

test("a search by label finds the action", () => {
  const found = filterRows(rowsOf(), "palette").map((row) => row.action.id);

  assert.deepEqual(found, ["palette.open"]);
});

test("a search by group finds every action in it", () => {
  const found = filterRows(rowsOf(), "composer").map((row) => row.action.id);

  assert.deepEqual(found, ["composer.flip", "composer.stash", "composer.mode"]);
});

test("a search by modifier symbols finds every Cmd+Shift binding", () => {
  const found = filterRows(rowsOf(), "⌘⇧").map((row) => row.action.id);

  assert.deepEqual(found, [
    "search.project",
    "composer.mode",
    "dictation.hold",
    "voice.mode",
    "deck.wall",
  ]);
});

test("a search by key finds the action holding it", () => {
  assert.deepEqual(
    filterRows(rowsOf(), "⌘k").map((row) => row.action.id),
    ["palette.open"],
  );
});

test("a search by modifier word works on any platform", () => {
  const other = shortcutRows(defaultBindings("other"), { platform: "other", desktopApp: false });

  assert.deepEqual(
    filterRows(other, "ctrl shift").map((row) => row.action.id),
    ["chat.recent.previous", "search.project", "dictation.hold", "voice.mode", "deck.wall"],
  );
});

test("an empty search keeps every row", () => {
  assert.equal(filterRows(rowsOf(), "  ").length, rowsOf().length);
});

test("a search that matches nothing keeps nothing", () => {
  assert.deepEqual(filterRows(rowsOf(), "zzz"), []);
});
