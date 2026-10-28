import assert from "node:assert/strict";
import { test } from "node:test";

import { chat, env, NOW } from "../conversations/sidebar-groups-fixture.ts";
import type { SidebarModel } from "../shell/use-sidebar-model.ts";
import type { DeckState } from "./use-deck-state.ts";
import { deckTestRuntime } from "./deck-test-runtime.ts";

test("first Deck render saves slots before activity updates or a reorder", async () => {
  const runtime = await deckTestRuntime({
    react: `
      export const effects = [], calls = [];
      let state;
      export function useState(init) { calls.push('state'); state ??= init(); return [state]; }
      export function useMemo(run) { calls.push('memo'); return run(); }
      export function useEffect(effect) { calls.push('effect'); effects.push(effect); }
      export function useSyncExternalStore(subscribe, get) { calls.push('store'); return get(); }
    `,
    "../shortcuts/use-action-hotkey.ts": "export const useActionHotkey = () => {};",
    "./use-away.ts": "export const useAwayWatch = () => {};",
  });
  const saved = new Map<string, string>();
  const original = Object.getOwnPropertyDescriptor(globalThis, "window");

  Object.defineProperty(globalThis, "window", {
    configurable: true,
    value: {
      localStorage: {
        getItem: (key: string) => saved.get(key) ?? null,
        setItem: (key: string, value: string) => saved.set(key, value),
      },
    },
  });

  try {
    const { useDeckState } = await runtime.load<{
      useDeckState(sidebar: SidebarModel, shown: boolean): DeckState | null;
    }>("./use-deck-state.ts");
    const hooks = await runtime.load<{ effects: (() => void)[]; calls: string[] }>("react");
    const first = {
      ...chat("first", null, new Date(NOW).toISOString()),
      status: "running" as const,
    };
    const second = {
      ...first,
      conversation_id: "second",
      last_activity_at: new Date(NOW - 1_000).toISOString(),
    };
    const sidebar = {
      index: { envs: [env({ chats: [first, second] })] },
      now: NOW,
    } as SidebarModel;
    const initial = useDeckState(sidebar, true);
    const order = [...hooks.calls];

    hooks.effects.forEach((effect) => effect());
    assert.deepEqual(JSON.parse(saved.get("zenro.deck-slots") ?? "[]"), [
      "vps:first",
      "vps:second",
    ]);

    sidebar.index.envs = [
      env({
        chats: [
          {
            ...second,
            last_activity_at: new Date(NOW + 1_000).toISOString(),
            marks: { ...second.marks, pinned: true },
          },
          first,
        ],
      }),
    ];
    hooks.calls.length = 0;
    const updated = useDeckState(sidebar, true);

    assert.deepEqual(updated?.chatIds, initial?.chatIds);
    assert.deepEqual(hooks.calls, order);
    hooks.calls.length = 0;
    assert.equal(useDeckState(sidebar, false), null);
    assert.deepEqual(hooks.calls, order);
  } finally {
    await runtime.close();

    if (original) {
      Object.defineProperty(globalThis, "window", original);
    } else {
      Reflect.deleteProperty(globalThis, "window");
    }
  }
});
