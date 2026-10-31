import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import { chatGroupsKey, conversationsKey } from "../environments/env-query-keys.ts";

test("the groups key sits under the conversations key, so a list refresh refreshes groups", async () => {
  const client = new QueryClient();

  client.setQueryData(chatGroupsKey("a"), []);
  client.setQueryData(chatGroupsKey("b"), []);
  await client.invalidateQueries({ queryKey: conversationsKey("a") });

  assert.equal(client.getQueryState(chatGroupsKey("a"))?.isInvalidated, true);
  assert.equal(client.getQueryState(chatGroupsKey("b"))?.isInvalidated, false);
  client.clear();
});

test("the chat list itself is not the groups list, so exact reads of it stay a chat list", () => {
  const client = new QueryClient();

  client.setQueryData(conversationsKey("a"), ["chat"]);
  client.setQueryData(chatGroupsKey("a"), ["group"]);

  assert.deepEqual(client.getQueryData(conversationsKey("a")), ["chat"]);
  client.clear();
});
