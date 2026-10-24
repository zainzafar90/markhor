// Target safety (nothing but loopback http roots, checked before any token is
// sent), server-authoritative queue order, and local text attached only to
// rows a verified receipt proves are ours.

import assert from "node:assert/strict";
import { test } from "node:test";
import { parseQueueView } from "../src/intake/intake-api.ts";
import { queueRows } from "../src/intake/queue-rows.ts";
import { freezeIntent } from "../src/intake/submission.ts";
import { checkTarget, loadSavedTarget, saveTarget } from "../src/intake/target.ts";
import {
  TARGET,
  acceptedRecord as settledBy,
  bindingFor,
  memoryStorage,
} from "./helpers/fakes.mjs";

test("loopback http roots are accepted and bound to origin plus conversation", () => {
  for (const base of ["http://127.0.0.1:7411", "http://localhost:7410/", "http://[::1]:7411"]) {
    const checked = checkTarget(base, "conv-browser");
    assert.equal(checked.ok, true, base);
    assert.equal(checked.target.key, `${new URL(base).origin}|conv-browser`);
  }
});

test("unsafe targets are refused before a token could be sent", () => {
  const unsafe = [
    "https://127.0.0.1:7411",
    "http://example.com:7411",
    "http://192.168.1.20:7411",
    "http://127.0.0.1.evil.example",
    "http://user:pw@127.0.0.1:7411",
    "http://127.0.0.1@evil.example",
    "http://127.0.0.1:7411/?token=x",
    "http://127.0.0.1:7411/#frag",
    "http://127.0.0.1:7411/api",
    "javascript:alert(1)",
    "127.0.0.1:7411",
  ];
  for (const base of unsafe) assert.equal(checkTarget(base, "conv-browser").ok, false, base);
  assert.equal(checkTarget("http://127.0.0.1:7411", "bad id!").ok, false);
});

test("only the address and conversation are remembered, never a token", () => {
  const storage = memoryStorage();
  saveTarget(storage, { apiBase: "http://127.0.0.1:7410", conversationId: "conv-x" });
  assert.deepEqual(loadSavedTarget(storage), {
    apiBase: "http://127.0.0.1:7410",
    conversationId: "conv-x",
  });
  const everything = [...Array(storage.length).keys()]
    .map((i) => storage.getItem(storage.key(i)))
    .join();
  assert.ok(!/token/i.test(everything));
});

const view = (environmentId, entries) =>
  parseQueueView({
    environment_id: environmentId,
    conversation_id: "conv-1",
    journal_generation: 1,
    watermark: 9,
    entries,
  });

async function acceptedRecord(commandId, text, position, environmentId = "env-a") {
  const r = await freezeIntent(bindingFor(TARGET, environmentId), text, commandId, 1000);
  return settledBy(r, position);
}

test("queue rows follow server positions, not local send times", async () => {
  const mine = await acceptedRecord("cmd-mac", "from this tab", 3);
  const rows = queueRows(
    view("env-a", [
      { position: 3, command_id: "cmd-mac", model: "m", event_seq: 7 },
      { position: 2, command_id: "cmd-phone", model: "m", event_seq: 6 },
    ]),
    [mine],
  );
  assert.deepEqual(
    rows.map((r) => [r.position, r.commandId, r.text]),
    [
      [2, "cmd-phone", null],
      [3, "cmd-mac", "from this tab"],
    ],
  );
});

test("local text is never attached to rows a verified receipt does not prove", async () => {
  const unconfirmed = { ...(await acceptedRecord("cmd-u", "unverified", 1)), state: "unconfirmed" };
  const otherEnv = await acceptedRecord("cmd-e", "other environment", 2, "env-b");
  const wrongSlot = await acceptedRecord("cmd-p", "position mismatch", 9);
  const rows = queueRows(
    view("env-a", [
      { position: 1, command_id: "cmd-u", model: "m", event_seq: 1 },
      { position: 2, command_id: "cmd-e", model: "m", event_seq: 2 },
      { position: 3, command_id: "cmd-p", model: "m", event_seq: 3 },
    ]),
    [unconfirmed, otherEnv, wrongSlot],
  );
  assert.deepEqual(
    rows.map((r) => r.text),
    [null, null, null],
  );
});

test("malformed server data is rejected rather than shown as an empty queue", () => {
  assert.throws(() => parseQueueView({ conversation_id: "c", entries: "nope" }));
  assert.throws(() =>
    parseQueueView({ conversation_id: "c", journal_generation: 1, watermark: 0, entries: [] }),
  );
  assert.throws(() => parseQueueView(null));
});
