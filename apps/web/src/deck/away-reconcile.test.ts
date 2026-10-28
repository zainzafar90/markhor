import assert from "node:assert/strict";
import { test } from "node:test";

import type { AwayEntry } from "./away-changes.ts";
import * as away from "./away-store.ts";

const entry = (id: string, reason: AwayEntry["reason"] = "finished"): AwayEntry => ({
  key: `mac:${id}`,
  id,
  envKey: "mac",
  reason,
});

test("stale return rows can be reconciled when fresh changes arrive", () => {
  assert.equal(typeof away.reconcileAway, "function");
  away.reconcileAway(10, 20, []);
  away.reconcileAway(10, 20, [entry("late")]);

  assert.equal(away.walkAway(null)?.id, "late");
  away.dismissAway();
});

test("reconciliation preserves catch-up progress and does not reopen a dismissed break", () => {
  assert.equal(typeof away.reconcileAway, "function");
  away.showAway(30, 40, [entry("a"), entry("b")]);
  assert.equal(away.walkAway(null)?.id, "a");

  away.reconcileAway(30, 40, [entry("a"), entry("b"), entry("urgent", "asked")]);
  assert.equal(away.walkAway(null)?.id, "urgent");
  assert.equal(away.walkAway(null)?.id, "b");
  assert.equal(away.walkAway(null), null);

  away.reconcileAway(30, 40, [entry("late")]);
  assert.equal(away.walkAway(null), null);

  away.reconcileAway(50, 60, [entry("next-break")]);
  away.dismissAway();
  away.reconcileAway(50, 60, [entry("next-break"), entry("late")]);
  assert.equal(away.walkAway(null), null);
});
