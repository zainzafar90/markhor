import assert from "node:assert/strict";
import { test } from "node:test";

import { highlightReading } from "./voice-reading-highlight.ts";

test("a newly spoken paragraph is highlighted and scrolled into view once", () => {
  const attributes = new Set<string>();
  let scrolled = 0;
  const paragraph = {
    setAttribute: (name: string) => attributes.add(name),
    removeAttribute: (name: string) => attributes.delete(name),
    hasAttribute: (name: string) => attributes.has(name),
    closest: () => null,
    scrollIntoView: () => (scrolled += 1),
  };
  const root = {
    querySelectorAll: () => (attributes.size > 0 ? [paragraph] : []),
    querySelector: () => ({ children: { item: () => paragraph } }),
  };

  Object.assign(globalThis, { CSS: { escape: (value: string) => value }, document: root });

  try {
    const state = {
      kind: "reading",
      phase: "speaking",
      owner: { conversationId: "c", runId: "r" },
      index: 0,
      total: 1,
      segment: { blockId: "b", blockIndex: 0, text: "hello" },
    } as const;

    highlightReading(state);
    highlightReading(state);

    assert.equal(attributes.has("data-reading"), true);
    assert.equal(scrolled, 1);
  } finally {
    Reflect.deleteProperty(globalThis, "CSS");
    Reflect.deleteProperty(globalThis, "document");
  }
});
