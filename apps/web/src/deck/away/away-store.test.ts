import assert from "node:assert/strict";
import { test } from "node:test";

import type { AwayEntry } from "./away-changes.ts";
import { dismissAway, showAway, walkAway } from "./away-store.ts";

function entry(id: string): AwayEntry {
  return { key: `mac:${id}`, id, envKey: "mac", reason: "asked" };
}

test("catch up walks in order, then ends and leaves next up alone", () => {
  showAway(1, 2, [entry("a"), entry("b")]);

  assert.equal(walkAway(null)?.id, "a");
  assert.equal(walkAway("a")?.id, "b");
  assert.equal(walkAway("b"), null);
  assert.equal(walkAway(null), null);
});

test("the open chat is skipped", () => {
  showAway(1, 2, [entry("a"), entry("b")]);

  assert.equal(walkAway("a")?.id, "b");
  dismissAway();
});

test("dismiss ends the walk", () => {
  showAway(1, 2, [entry("a")]);
  dismissAway();

  assert.equal(walkAway(null), null);
});
