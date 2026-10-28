import assert from "node:assert/strict";
import { test } from "node:test";

import { createElement, type ComponentType } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { chat, env, NOW } from "../conversations/sidebar-groups-fixture.ts";
import { summaryRows } from "../conversations/sidebar-chat-rows.ts";
import { deckTestRuntime } from "./deck-test-runtime.ts";

class CardElement extends EventTarget {
  tagName = "BUTTON";
  isContentEditable = false;
}

function key(card: CardElement, letter: string, over: Record<string, unknown> = {}): Event {
  const event = new Event("keydown", { cancelable: true });

  Object.assign(event, {
    key: letter,
    ctrlKey: false,
    altKey: false,
    metaKey: false,
    shiftKey: false,
    repeat: false,
    isComposing: false,
    ...over,
  });
  card.dispatchEvent(event);

  return event;
}

test("focused card Y and N use the button decisions, ignoring typing and busy keys", async () => {
  const runtime = await deckTestRuntime({
    react: `
      export const refs = [], effects = [];
      export function useRef(current) { const ref = {current}; refs.push(ref); return ref; }
      export function useEffect(effect) { effects.push(effect); }
    `,
    "./use-deck-ask.ts": `
      export const calls = [], state = {kind: 'idle'};
      export const useDeckAsk = () => ({kind: 'approval', approvalId: 'approval', summary: 'Continue?'});
      export const useDeckDecision = () => ({state, decide: value => calls.push(value)});
    `,
  });
  const original = Object.getOwnPropertyDescriptor(globalThis, "HTMLElement");

  Object.defineProperty(globalThis, "HTMLElement", { configurable: true, value: CardElement });

  try {
    const { DeckCardAsk } = await runtime.load<{
      DeckCardAsk: ComponentType<{ row: ChatRow; onOpen(): void }>;
    }>("./deck-card-ask.tsx");
    const hooks = await runtime.load<{
      refs: { current: unknown }[];
      effects: (() => (() => void) | void)[];
    }>("react");
    const decisions = await runtime.load<{ calls: string[]; state: { kind: string } }>(
      "./use-deck-ask.ts",
    );
    const row = summaryRows(
      env({
        chats: [{ ...chat("ask", null, new Date(NOW).toISOString()), attention: "approval" }],
      }),
      NOW,
    )[0]!;
    const card = new CardElement();
    const mount = (): (() => void)[] => {
      hooks.refs.length = 0;
      hooks.effects.length = 0;
      renderToStaticMarkup(createElement(DeckCardAsk, { row, onOpen() {} }));
      hooks.refs.forEach((ref) => {
        ref.current = { closest: () => card };
      });

      return hooks.effects.map((effect) => effect()).filter((cleanup) => cleanup !== undefined);
    };
    const cleanup = mount();

    assert.equal(key(card, "Y").defaultPrevented, true);
    assert.equal(key(card, "n").defaultPrevented, true);
    assert.deepEqual(decisions.calls, ["allow", "deny"]);
    assert.equal(key(new CardElement(), "y").defaultPrevented, false);
    assert.equal(key(card, "x").defaultPrevented, false);

    for (const over of [
      { repeat: true },
      { isComposing: true },
      { ctrlKey: true },
      { metaKey: true },
      { altKey: true },
    ]) {
      assert.equal(key(card, "y", over).defaultPrevented, false);
    }

    for (const tag of ["INPUT", "TEXTAREA", "SELECT"]) {
      card.tagName = tag;
      assert.equal(key(card, "y").defaultPrevented, false);
    }

    card.tagName = "SPAN";
    card.isContentEditable = true;
    assert.equal(key(card, "n").defaultPrevented, false);
    assert.deepEqual(decisions.calls, ["allow", "deny"]);
    cleanup.forEach((dispose) => dispose());
    card.isContentEditable = false;
    decisions.state.kind = "sending";
    const busyCleanup = mount();

    assert.equal(key(card, "y").defaultPrevented, false);
    assert.deepEqual(decisions.calls, ["allow", "deny"]);
    busyCleanup.forEach((dispose) => dispose());
  } finally {
    await runtime.close();

    if (original) {
      Object.defineProperty(globalThis, "HTMLElement", original);
    } else {
      Reflect.deleteProperty(globalThis, "HTMLElement");
    }
  }
});
