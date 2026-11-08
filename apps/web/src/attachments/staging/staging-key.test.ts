import assert from "node:assert/strict";
import { test } from "node:test";

import { chatOfStagingKey, editStagingKey } from "./staging-key.ts";

test("the edit tray key keeps the chat id recoverable", () => {
  const key = editStagingKey("chat-1", "block-9");

  assert.notEqual(key, "chat-1");
  assert.equal(chatOfStagingKey(key), "chat-1");
  assert.equal(chatOfStagingKey("chat-1"), "chat-1");
});
