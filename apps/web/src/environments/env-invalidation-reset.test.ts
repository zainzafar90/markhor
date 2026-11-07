import assert from "node:assert/strict";
import { test } from "node:test";

import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { fileTextKey } from "../files/file-read-keys.ts";
import { resetKeys } from "./env-invalidation.ts";

const BASE = {
  environment_id: "e",
  journal_generation: 1,
  seq: 1,
  conversation_id: "c1",
  run_id: null,
  command_id: null,
  at: "2026-10-26T09:00:00Z",
};

function isPrefix(prefix: readonly unknown[], key: readonly unknown[]): boolean {
  return prefix.every((part, at) => key[at] === part);
}

function eventOf(type: string): MarkhorEvent {
  return { ...BASE, type, data: {} } as MarkhorEvent;
}

test("a folder change resets that chat's file text and images", () => {
  const keys = resetKeys("vps", eventOf("conversation.folder_changed"));

  assert.ok(keys.some((key) => isPrefix(key, fileTextKey("vps", "c1", "a.ts", null))));
  assert.ok(!keys.some((key) => isPrefix(key, fileTextKey("vps", "c2", "a.ts", null))));
  assert.equal(keys.length, 2);
});

test("other events and the refresh-all call reset nothing", () => {
  assert.deepEqual(resetKeys("vps", eventOf("file.saved")), []);
  assert.deepEqual(resetKeys("vps", null), []);
});
