import assert from "node:assert/strict";
import { after, before, test } from "node:test";

import { createElement, type ComponentType } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import type { SidebarProps } from "../conversations/conversation-sidebar.tsx";
import { chat, env, NOW } from "../conversations/sidebar-groups-fixture.ts";
import { summaryRows, type ChatRow } from "../conversations/sidebar-chat-rows.ts";
import type { SidebarModel } from "../shell/use-sidebar-model.ts";
import { deckTestRuntime } from "./deck-test-runtime.ts";
import type { DeckState } from "./use-deck-state.ts";

let runtime: Awaited<ReturnType<typeof deckTestRuntime>>;

before(async () => {
  runtime = await deckTestRuntime({
    "../conversations/sidebar-actions.ts": "export const useSidebarActions = () => ({});",
    "../conversations/sidebar-item-view.tsx": "export const SidebarItemView = () => 'shelf row';",
    "../conversations/chat-row-line.tsx": "export const ChatRowLine = () => 'shelf row';",
    "../conversations/sidebar-settings.tsx": "export const SidebarSettings = () => null;",
    "./deck-header.tsx": "export const DeckHeader = () => null;",
    "./deck-away-box.tsx": "export const DeckAwayBox = () => null;",
    "./deck-footer.tsx": "export const DeckFooter = () => null;",
    "./deck-list.tsx": "export const DeckList = () => 'Nothing live';",
    "./deck-view-pills.tsx": "export const DeckViewPills = () => null;",
    "./deck-peek.tsx": "export const DeckPeek = () => null;",
    "./use-deck-peek.ts": "export const useDeckPeek = () => ({state: {kind: 'closed'}});",
    "../usage/usage-island.tsx": "export const UsageIsland = () => null;",
  });
});

after(async () => runtime?.close());

test("Deck shows chat loading and failure with retry before empty content", async () => {
  const { Deck } = await runtime.load<{
    Deck: ComponentType<{ state: DeckState; sidebar: SidebarProps }>;
  }>("./deck.tsx");
  const state: DeckState = {
    rows: [],
    deck: { cards: [], shelf: [] },
    chatIds: [],
    waits: new Map(),
  };
  const render = (load: SidebarProps["load"]): string =>
    renderToStaticMarkup(
      createElement(Deck, { state, sidebar: { mode: "chats", load } as SidebarProps }),
    );
  const loading = render({ kind: "pending" });
  const failed = render({ kind: "failed", message: "offline", retry() {} });

  assert.match(loading, /Loading chats/);
  assert.doesNotMatch(loading, /Nothing live/);
  assert.match(failed, /role="alert"/);
  assert.match(failed, /Chats didn&#x27;t load: offline/);
  assert.match(failed, /Try again/);
  assert.doesNotMatch(failed, /Nothing live/);
  assert.match(render({ kind: "ready" }), /Nothing live/);
});

test("Shelf reuses list virtualization only past 150 rows", async () => {
  const { DeckShelf } = await runtime.load<{
    DeckShelf: ComponentType<{ rows: readonly ChatRow[] }>;
  }>("./deck-shelf.tsx");
  const rows = summaryRows(
    env({
      chats: Array.from({ length: 151 }, (_, index) =>
        chat(String(index), null, new Date(NOW).toISOString()),
      ),
    }),
    NOW,
  );
  const small = renderToStaticMarkup(createElement(DeckShelf, { rows: rows.slice(0, 150) }));
  const large = renderToStaticMarkup(createElement(DeckShelf, { rows }));

  assert.equal(small.match(/shelf row/g)?.length, 150);
  assert.doesNotMatch(small, /data-virtual/);
  assert.match(large, /data-virtual="true"/);
  assert.ok((large.match(/shelf row/g)?.length ?? 0) < 151);
});

test("a hidden Deck skips chat mapping and sorting while preserving hooks", async () => {
  const hiddenRuntime = await deckTestRuntime({
    "./deck-slots-store.ts":
      "export const useDeckSlots = () => []; export const rememberDeckSlots = () => {};",
    "../shortcuts/use-action-hotkey.ts": "export const useActionHotkey = () => {};",
    "./deck-model.ts":
      "export function buildDeck() { throw new Error('sorted hidden Deck'); } export const slotKey = () => '';",
  });
  const sidebar = {
    index: {
      get envs(): SidebarModel["index"]["envs"] {
        throw new Error("mapped hidden Deck");
      },
    },
    now: NOW,
  } as SidebarModel;

  try {
    const { useDeckState } = await hiddenRuntime.load<{
      useDeckState(sidebar: SidebarModel, shown: boolean): DeckState | null;
    }>("./use-deck-state.ts");
    const Hidden = (): string => String(useDeckState(sidebar, false));

    assert.equal(renderToStaticMarkup(createElement(Hidden)), "null");
  } finally {
    await hiddenRuntime.close();
  }
});
