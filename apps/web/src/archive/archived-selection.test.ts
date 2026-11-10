import assert from "node:assert/strict";
import test from "node:test";

import type { AppSession } from "../app/app-session.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import {
  chosenEntries,
  restorableIds,
  unarchiveEntries,
  type ArchivedEntry,
} from "./archived-selection.ts";

function entry(id: string, ok: boolean, away = false): ArchivedEntry {
  const chat = {
    conversation_id: id,
    chat_move: away
      ? { direction: "to", stage: "done", machine: "mac", other_conversation_id: "x" }
      : undefined,
  } as unknown as ConversationSummary;
  const session = {
    api: { unarchiveConversation: async () => ({ kind: ok ? "ok" : "failed" }) },
  } as unknown as AppSession;

  return { session, chat };
}

test("moved-away chats are not restorable here", () => {
  const entries = [entry("a", true), entry("b", true, true)];

  assert.deepEqual(restorableIds(entries), ["a"]);
  assert.equal(chosenEntries(entries, new Set(["a", "b"])).length, 1);
});

test("unarchive splits restored from failed", async () => {
  const done = await unarchiveEntries([entry("a", true), entry("b", false)]);

  assert.deepEqual(
    done.restored.map((each) => each.chat.conversation_id),
    ["a"],
  );
  assert.deepEqual(
    done.failed.map((each) => each.chat.conversation_id),
    ["b"],
  );
});
