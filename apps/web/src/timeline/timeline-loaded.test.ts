import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { loadedTimeline } from "./timeline-loaded.ts";

test("offline minimap groups loaded prompts within the slot budget", () => {
  const blocks = [1, 4, 8, 12, 15].map((ordinal) => ({ kind: "user_text", ordinal }) as Block);
  const result = loadedTimeline(blocks, 2, "env");

  assert.equal(result.turns, 5);
  assert.equal(result.last_ordinal, 15);
  assert.deepEqual(result.groups, [
    { ordinal: 1, turns: 3 },
    { ordinal: 12, turns: 2 },
  ]);
});

test("offline minimap excludes rewound prompts and non-prompts", () => {
  const blocks = [
    { kind: "user_text", ordinal: 1 },
    { kind: "user_text", ordinal: 2, rewound: {} },
    { kind: "assistant_text", ordinal: 3 },
  ] as Block[];

  assert.equal(loadedTimeline(blocks, 10, "env").turns, 1);
  assert.deepEqual(loadedTimeline(blocks, 0, "env").groups, []);
});
