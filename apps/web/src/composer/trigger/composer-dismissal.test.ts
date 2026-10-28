import assert from "node:assert/strict";
import { test } from "node:test";

import { isDismissed } from "./composer-dismissal.ts";
import { findTrigger } from "./composer-trigger.ts";

test("editing an escaped command reopens its suggestions", () => {
  const dismissed = { start: 0, char: "/", query: "rev" };

  assert.equal(isDismissed(findTrigger("/rev", 4, false), dismissed), true);
  assert.equal(isDismissed(findTrigger("/review", 7, false), dismissed), false);
});
