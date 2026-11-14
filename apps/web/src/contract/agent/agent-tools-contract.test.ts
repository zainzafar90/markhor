import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { staleKeys } from "../../environments/env-invalidation.ts";
import { foldEvent } from "../../transcript/fold/transcript-fold.ts";
import { readProjectAgentTools, readProjectAgentToolsReply } from "./agent-tools-contract.ts";
import { parseWith } from "../contract-reader.ts";
import { readConversationList } from "../conversation/conversation-contract.ts";
import { readEvent } from "../run/event-contract.ts";

const DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function record(value: unknown): Record<string, unknown> {
  assert.ok(typeof value === "object" && value !== null && !Array.isArray(value));

  return Object.fromEntries(Object.entries(value));
}

function fixture(name: string): Record<string, unknown> {
  return record(JSON.parse(readFileSync(new URL(`${name}.json`, DIR), "utf8")));
}

function listWith(patch: Record<string, unknown>): Record<string, unknown> {
  const list = fixture("conversation-list");
  const items = list["conversations"];

  assert.ok(Array.isArray(items));

  return { ...list, conversations: [{ ...record(items[0]), ...patch }] };
}

test("the agent-tools fixtures read, so a server change shows up here", () => {
  assert.equal(readProjectAgentTools(fixture("project-agent-tools")).enabled, true);
  assert.equal(readProjectAgentToolsReply(fixture("reply-project-agent-tools")).enabled, true);
});

test("show reads from the fixtures and is false when an older server omits it", () => {
  const { show: _drop, ...older } = fixture("project-agent-tools");

  assert.equal(readProjectAgentTools(fixture("project-agent-tools")).show, true);
  assert.equal(readProjectAgentToolsReply(fixture("reply-project-agent-tools")).show, false);
  assert.equal(readProjectAgentTools(older).show, false);
});

test("own_mcp reads from the fixtures and is false when an older server omits it", () => {
  const { own_mcp: _drop, ...older } = fixture("project-agent-tools");

  assert.equal(readProjectAgentTools(fixture("project-agent-tools")).own_mcp, true);
  assert.equal(readProjectAgentToolsReply(fixture("reply-project-agent-tools")).own_mcp, false);
  assert.equal(readProjectAgentTools(older).own_mcp, false);
});

test("an agent-tools body with an extra key still reads", () => {
  const body = { ...fixture("project-agent-tools"), extra: 1 };

  assert.equal(parseWith(readProjectAgentTools, body).ok, true);
});

test("mcp.tool_called reads instead of failing as an unknown event", () => {
  const event = readEvent(fixture("event-mcp-tool-called"));

  assert.equal(event.type, "mcp.tool_called");
  assert.equal(event.type === "mcp.tool_called" ? event.data.outcome : null, "refused");
  assert.equal(event.type === "mcp.tool_called" ? event.data.target : "x", null);
});

test("an mcp.tool_called outcome outside the contract is refused", () => {
  const event = fixture("event-mcp-tool-called");
  const bad = { ...event, data: { ...record(event["data"]), outcome: "maybe" } };

  assert.equal(parseWith(readEvent, bad).ok, false);
});

test("mcp.tool_called adds no transcript block and refreshes nothing", () => {
  const event = readEvent(fixture("event-mcp-tool-called"));
  const lookup = {
    get: () => undefined,
    nextOrdinal: () => 1,
    from: () => [],
    rewoundBy: () => [],
  };

  assert.deepEqual(foldEvent(event, lookup), []);
  assert.deepEqual(staleKeys("vps", event), []);
});

test("a chat without started_by reads as started by a person", () => {
  const [chat] = readConversationList(listWith({})).conversations;

  assert.equal(chat?.started_by, undefined);
});

test("started_by reads as the parent chat id", () => {
  const parent = "01920000-0000-7000-8000-00000000c002";
  const [chat] = readConversationList(listWith({ started_by: parent })).conversations;

  assert.equal(chat?.started_by, parent);
});

test("a started_by that is null or not an id is refused, not read as a person", () => {
  assert.equal(parseWith(readConversationList, listWith({ started_by: null })).ok, false);
  assert.equal(parseWith(readConversationList, listWith({ started_by: "nope" })).ok, false);
});
