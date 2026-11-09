import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseJsonText } from "../contract/contract-reader.ts";
import { readEvent, type MarkhorEvent } from "../contract/run/event-contract.ts";
import { acpStatusMoved } from "./sync-acp-status.ts";

function fixture(name: string, patch: Record<string, unknown>): MarkhorEvent {
  const raw = JSON.parse(
    readFileSync(
      new URL(`../../../../crates/contract/fixtures/${name}.json`, import.meta.url),
      "utf8",
    ),
  );
  const parsed = parseJsonText(readEvent, JSON.stringify({ ...raw, ...patch }));

  assert.ok(parsed.ok);

  return parsed.value;
}

const CHAT = "01920000-0000-7000-8000-00000000c002";

const started = (harness: string) =>
  fixture("event-run-started", {
    conversation_id: CHAT,
    data: { native_session_id: "n", model: "m", harness, acp_agent: "hermes" },
  });
const ended = (status: string) =>
  fixture("event-run-ended", {
    conversation_id: CHAT,
    data: { status, error: null },
  });

test("an ACP run start refreshes the status and marks the chat", () => {
  const chats = new Set<string>();

  assert.equal(acpStatusMoved(started("acp"), chats), true);
  assert.equal(chats.has(CHAT), true);
  assert.equal(acpStatusMoved(ended("completed"), chats), true);
});

test("other chats refresh only when a run fails", () => {
  const chats = new Set<string>();

  assert.equal(acpStatusMoved(started("claude"), chats), false);
  assert.equal(acpStatusMoved(ended("completed"), chats), false);
  assert.equal(acpStatusMoved(ended("failed"), chats), true);
});
