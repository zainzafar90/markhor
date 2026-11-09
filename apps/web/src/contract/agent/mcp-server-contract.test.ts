import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { staleKeys } from "../../environments/env-invalidation.ts";
import { foldEvent } from "../../transcript/fold/transcript-fold.ts";
import { parseWith } from "../contract-reader.ts";
import { readEvent } from "../run/event-contract.ts";
import { readChatUsageReply } from "./usage-summary-contract.ts";

const DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

const LOOKUP = {
  get: () => undefined,
  nextOrdinal: () => 1,
  from: () => [],
  rewoundBy: () => [],
};

function fixture(name: string): Record<string, unknown> {
  return JSON.parse(readFileSync(new URL(`${name}.json`, DIR), "utf8"));
}

test("a run.mcp_server event reads, adds no block, and refreshes chat usage", () => {
  const event = readEvent(fixture("event-run-mcp-server"));

  assert.equal(event.type, "run.mcp_server");
  assert.equal(event.type === "run.mcp_server" ? event.data.state : null, "needs_auth");
  assert.deepEqual(foldEvent(event, LOOKUP), []);
  assert.ok(staleKeys("vps", event).length > 0);
});

test("a removed server state reads", () => {
  const removed = { ...fixture("event-run-mcp-server"), data: { name: "x", state: "removed" } };

  assert.equal(parseWith(readEvent, removed).ok, true);
});

test("a server state outside the contract is refused", () => {
  const bad = { ...fixture("event-run-mcp-server"), data: { name: "x", state: "great" } };

  assert.equal(parseWith(readEvent, bad).ok, false);
});

test("the chat usage reply carries servers, and an older server means none", () => {
  const reply = fixture("reply-chat-usage");

  assert.deepEqual(
    readChatUsageReply(reply).mcp_servers.map((server) => server.state),
    ["connected", "needs_auth"],
  );

  const { mcp_servers: _dropped, ...older } = reply;

  assert.deepEqual(readChatUsageReply(older).mcp_servers, []);
});

test("a run.commands_changed event adds no block and refreshes that chat's commands", () => {
  const event = readEvent(fixture("event-run-commands-changed"));
  const names = staleKeys("vps", event).map((key) => key.join("/"));

  assert.equal(event.type, "run.commands_changed");
  assert.deepEqual(foldEvent(event, LOOKUP), []);
  assert.ok(names.includes(`env/vps/agent-commands/${event.conversation_id}`));
  assert.ok(!names.includes("env/vps/conversations"));
});
