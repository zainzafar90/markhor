import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readEvent } from "../contract/run/event-contract.ts";
import { staleKeys } from "./env-invalidation.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

const CHAT = "01920000-0000-7000-8000-00000000c001";

function fixture(name: string) {
  return readEvent(JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8")));
}

test("a pick on any device refreshes the chat list and that chat's brief preview", () => {
  const keys = staleKeys("mac", fixture("event-conversation-agent-switched.json"));

  assert.deepEqual(keys, [
    ["env", "mac", "conversations"],
    ["env", "mac", "handoff", CHAT],
  ]);
});

test("the first turn on the new agent ends the pending switch, so the preview refreshes", () => {
  const keys = staleKeys("mac", fixture("event-run-handoff.json"));

  assert.ok(keys.some((key) => key.join("/") === `env/mac/handoff/${CHAT}`));
});

test("an event unrelated to a switch leaves the brief preview alone", () => {
  const keys = staleKeys("mac", fixture("event-run-started.json"));

  assert.ok(!keys.some((key) => key[2] === "handoff"));
});
