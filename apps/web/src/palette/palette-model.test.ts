import assert from "node:assert/strict";
import { test } from "node:test";

import { actionItems, SETTING_ITEMS } from "./palette-actions.ts";
import { paletteItem, type PaletteItem, type PaletteSection } from "./palette-item.ts";
import { isListKey, nextActive, PAGE_SIZE, paletteKey, settleActive } from "./palette-keys.ts";
import { flatItems, messageQuery, paletteSections, type PaletteSources } from "./palette-model.ts";
import { escapeFrom, goBack, moveActive, openMenu, START_NAV, typeQuery } from "./palette-nav.ts";
import { hitItems, themeItems } from "./palette-sources.ts";
import { namedThemes } from "../theme/theme-named.ts";

const NOW = Date.parse("2026-10-25T12:00:00Z");
const CONTEXT = { frecency: new Map(), now: NOW };

function chat(title: string, recency: number): PaletteItem {
  return paletteItem(
    `chat:e:${title}`,
    title,
    [],
    { kind: "chat", envKey: "e", conversationId: title },
    { recency },
  );
}

const hit = {
  conversation_id: "c1",
  block_id: "b1",
  ordinal: 1,
  kind: "assistant_text" as const,
  snippet: "the queue was flaky",
};

function sources(hits = hitItems([hit], "e", () => "Queue chat")): PaletteSources {
  return {
    actions: actionItems({
      hasProjects: true,
      panel: "unavailable",
      newChatKeys: "⌘N",
      projectSearchKeys: "⇧⌘F",
      chat: null,
    }),
    chats: Array.from({ length: 12 }, (_, index) => chat(`chat ${index} queue`, index)),
    projects: [
      paletteItem("project:e:p", "Queue service", ["New chat"], {
        kind: "project",
        envKey: "e",
        projectId: "p",
      }),
    ],
    settings: SETTING_ITEMS,
    themes: themeItems(namedThemes()),
    hits,
    files: [],
    bookmarks: [],
  };
}

function toggle(panel: "open" | "unavailable"): PaletteItem | undefined {
  return actionItems({
    hasProjects: false,
    panel,
    newChatKeys: "",
    projectSearchKeys: "",
    chat: null,
  }).find((item) => item.key === "action:toggle-panel");
}

const ids = (sections: readonly PaletteSection[]): string[] => sections.map((each) => each.id);

test("empty query: actions, then recent chats newest first", () => {
  const sections = paletteSections("root", "", sources(), CONTEXT);

  assert.deepEqual(ids(sections), ["actions", "recent"]);
  assert.equal(sections[1]?.items.length, 8);
  assert.equal(sections[1]?.items[0]?.label, "chat 11 queue");
});

test("typing: chats, projects, actions, settings, then message hits last", () => {
  assert.deepEqual(ids(paletteSections("root", "queue", sources(), CONTEXT)), [
    "chats",
    "projects",
    "settings",
    "hits",
  ]);
  assert.deepEqual(ids(paletteSections("root", "theme", sources([]), CONTEXT)), [
    "actions",
    "settings",
  ]);
});

test("message hits arriving never move the rows above", () => {
  const before = flatItems(paletteSections("root", "queue", sources([]), CONTEXT));
  const after = flatItems(paletteSections("root", "queue", sources(), CONTEXT));

  assert.deepEqual(after.slice(0, before.length), before);
  assert.equal(after.at(-1)?.target.kind, "hit");
});

test("> limits to actions; message search only runs for plain root queries", () => {
  const sections = paletteSections("root", "> new", sources(), CONTEXT);

  assert.deepEqual(ids(sections), ["actions"]);
  assert.ok(sections[0]?.items.every((item) => item.label.toLowerCase().includes("new")));
  assert.equal(messageQuery("root", "> new"), "");
  assert.equal(messageQuery("theme", "dra"), "");
  assert.equal(messageQuery("root", " queue "), "queue");
});

test("submenus list projects or themes; disabled actions come from live state", () => {
  assert.deepEqual(ids(paletteSections("new-chat-in", "", sources(), CONTEXT)), ["projects"]);

  const themes = paletteSections("theme", "drac", sources(), CONTEXT)[0]?.items ?? [];

  assert.deepEqual(
    themes.map((item) => item.label),
    ["Dracula"],
  );

  assert.equal(toggle("unavailable")?.disabled, true);
  assert.equal(toggle("open")?.disabled, false);
  assert.equal(toggle("open")?.label, "Hide session panel");
});

test("going back from a submenu restores the root query and row", () => {
  const typed = moveActive(typeQuery(START_NAV, "the"), 3);
  const sub = typeQuery(openMenu(typed, "theme"), "drac");

  assert.equal(sub.menu, "theme");
  assert.deepEqual(goBack(sub), { menu: "root", query: "the", active: 3, root: null });
  assert.deepEqual(escapeFrom(sub), { kind: "back", nav: goBack(sub) });
  assert.deepEqual(escapeFrom(typed), { kind: "close" });
});

test("keys: arrows wrap, pages jump and clamp, Home/End skip disabled", () => {
  const disabled = [
    true,
    false,
    false,
    false,
    false,
    false,
    false,
    false,
    false,
    false,
    false,
    true,
  ];

  assert.ok(isListKey("PageDown") && !isListKey("ArrowLeft"));
  assert.equal(nextActive("ArrowDown", 10, disabled), 1);
  assert.equal(nextActive("ArrowUp", 1, disabled), 10);
  assert.equal(nextActive("PageDown", 1, disabled), 1 + PAGE_SIZE);
  assert.equal(nextActive("PageDown", 9, disabled), 10);
  assert.equal(nextActive("PageUp", 4, disabled), 1);
  assert.equal(nextActive("Home", 5, disabled), 1);
  assert.equal(nextActive("End", 5, disabled), 10);
  assert.equal(nextActive("ArrowDown", 0, [true, true]), -1);
  assert.equal(nextActive("PageDown", 0, []), -1);
});

test("keys an IME sends while composing never move, pick or go back", () => {
  for (const pressed of ["ArrowDown", "ArrowUp", "PageDown", "Enter", "Backspace"]) {
    assert.deepEqual(paletteKey(pressed, true, true), { kind: "none" });
  }

  assert.deepEqual(paletteKey("ArrowDown", false, false), { kind: "move", key: "ArrowDown" });
  assert.deepEqual(paletteKey("Enter", false, false), { kind: "pick" });
  assert.deepEqual(paletteKey("Backspace", false, true), { kind: "back" });
  assert.deepEqual(paletteKey("Backspace", false, false), { kind: "none" });
});

test("the active row settles onto an enabled row as the list changes", () => {
  assert.equal(settleActive(5, [false, false]), 0);
  assert.equal(settleActive(0, [true, false]), 1);
  assert.equal(settleActive(1, [false, false]), 1);
  assert.equal(settleActive(0, []), -1);
});

test("typing 'servers' or 'pair' finds Connections, which opens without a chat", () => {
  for (const query of ["servers", "pair", "connections"]) {
    const found = flatItems(paletteSections("root", query, sources([]), CONTEXT)).find(
      (item) => item.key === "action:connections",
    );

    assert.equal(found?.disabled, false, query);
    assert.deepEqual(found?.target, { kind: "action", action: "connections" }, query);
  }
});

test("the old Environments setting is gone, since Connections replaces it", () => {
  assert.equal(
    SETTING_ITEMS.some((item) => item.key === "setting:environments"),
    false,
  );
});
