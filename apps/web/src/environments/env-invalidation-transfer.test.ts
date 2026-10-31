import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readEvent } from "../contract/run/event-contract.ts";
import { staleKeys } from "./env-invalidation.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

const SOURCE = "01920000-0000-7000-8000-00000000c001";

const TARGET = "01920000-0000-7000-8000-00000000c002";

function fixture(name: string) {
  return readEvent(JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8")));
}

function paths(keys: readonly (readonly unknown[])[]): string[] {
  return keys.map((key) => key.join("/"));
}

test("a chat arriving on the target refreshes the list and that chat's history", () => {
  const keys = paths(staleKeys("mac", fixture("event-conversation-moved-in.json")));

  assert.ok(keys.includes("env/mac/conversations"));
  assert.ok(keys.includes(`env/mac/timeline/${TARGET}`));
  assert.ok(keys.includes(`env/mac/bookmarks/${TARGET}`));
  assert.ok(keys.includes(`env/mac/handoff/${TARGET}`));
});

test("moved blocks refresh the list and that chat's history", () => {
  const keys = paths(staleKeys("mac", fixture("event-conversation-blocks-moved.json")));

  assert.ok(keys.includes("env/mac/conversations"));
  assert.ok(keys.includes(`env/mac/timeline/${TARGET}`));
});

test("the source being archived refreshes the archive and the source chat", () => {
  const keys = paths(staleKeys("vps", fixture("event-conversation-moved-out.json")));

  assert.ok(keys.includes("env/vps/conversations"));
  assert.ok(keys.includes("env/vps/archived"));
  assert.ok(keys.includes(`env/vps/timeline/${SOURCE}`));
});

test("an event unrelated to a move leaves the archive alone", () => {
  const keys = paths(staleKeys("vps", fixture("event-run-started.json")));

  assert.ok(!keys.includes("env/vps/archived"));
});
