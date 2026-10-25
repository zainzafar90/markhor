import assert from "node:assert/strict";
import { test } from "node:test";

import type { ZenroEvent } from "../contract/event-contract.ts";
import { staleKeys } from "./env-invalidation.ts";

function bookmarked(conversationId: string | null): ZenroEvent {
  return {
    environment_id: "e",
    journal_generation: 1,
    seq: 1,
    conversation_id: conversationId,
    run_id: null,
    command_id: null,
    at: "2026-10-25T00:00:00Z",
    type: "message.bookmarked",
    data: { block_id: "cmd:a", bookmarked: true },
  };
}

test("a bookmark refreshes that chat's minimap and bookmark list in that environment only", () => {
  const keys = staleKeys("mac", bookmarked("chat-1"));

  assert.deepEqual(keys, [
    ["env", "mac", "conversations"],
    ["env", "mac", "timeline", "chat-1", "turns"],
    ["env", "mac", "bookmarks", "chat-1"],
  ]);
});

test("a bookmark never refreshes the previews, which cannot change", () => {
  const keys = staleKeys("mac", bookmarked("chat-1"));

  assert.ok(!keys.some((key) => key[4] === "preview"));
});
