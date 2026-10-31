import assert from "node:assert/strict";
import { test } from "node:test";

import { groupListFailure } from "./chat-group-list-failure.ts";

test("a failed first group read says chats are ungrouped, not that no groups exist", () => {
  assert.equal(
    groupListFailure("Mac", undefined, new Error("Network lost")),
    "Comparisons on Mac didn't load: Network lost. Chats are shown without comparison groups.",
  );
});

test("a failed refresh distinguishes cached comparison groups", () => {
  assert.equal(
    groupListFailure("VPS", [], new Error("Unavailable")),
    "Comparisons on VPS didn't refresh: Unavailable. Showing the last loaded comparison groups.",
  );
});

test("a successful group read has no failure message", () => {
  assert.equal(groupListFailure("Mac", [], null), null);
});
