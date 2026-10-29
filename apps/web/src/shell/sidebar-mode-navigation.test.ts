import assert from "node:assert/strict";
import { test } from "node:test";

import type { SidebarMode } from "../conversations/sidebar-rail.tsx";
import { chooseSidebarMode } from "./sidebar-mode-navigation.ts";

function navigation(open: boolean) {
  const modes: SidebarMode[] = [];
  const changes: boolean[] = [];

  return {
    sidebar: { mode: "chats" as const, setMode: (mode: SidebarMode) => modes.push(mode) },
    drawer: { open, setOpen: (next: boolean) => changes.push(next) },
    modes,
    changes,
  };
}

test("medium rail toggles its current mode and opens a different mode", () => {
  const state = navigation(true);

  chooseSidebarMode("chats", state.sidebar, state.drawer, "medium");
  chooseSidebarMode("settings", state.sidebar, state.drawer, "medium");
  assert.deepEqual(state.modes, ["chats", "settings"]);
  assert.deepEqual(state.changes, [false, true]);
});

test("phone and wide mode selection preserves drawer visibility", () => {
  const state = navigation(false);

  chooseSidebarMode("settings", state.sidebar, state.drawer, "phone");
  chooseSidebarMode("chats", state.sidebar, state.drawer, null);
  assert.deepEqual(state.modes, ["settings", "chats"]);
  assert.deepEqual(state.changes, []);
});
