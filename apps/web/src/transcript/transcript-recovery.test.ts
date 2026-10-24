import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlockPage, runStatusBlockId, textBlockId } from "../contract/block-contract.ts";
import { readEvent, type EventBody, type ZenroEvent } from "../contract/event-contract.ts";
import type { ReconcileOutcome } from "../contract/reconcile-contract.ts";
import { createTranscriptStore, type TranscriptStore } from "./transcript-store.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): ZenroEvent {
  return readEvent(JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8")));
}

const accepted = fixture("event-command-accepted.json");
const { type: _type, data: _data, ...envelope } = fixture("event-run-reconciled.json");
const runId = envelope.run_id ?? "";
const userId = `cmd:${envelope.command_id ?? ""}`;
const page = readBlockPage(JSON.parse(readFileSync(new URL("block-page.json", FIXTURES), "utf8")));

function at(seq: number, body: EventBody): ZenroEvent {
  return { ...envelope, seq, ...body };
}

async function crashed(before: readonly EventBody[] = []): Promise<TranscriptStore> {
  const store = createTranscriptStore(envelope.conversation_id, {
    getBlocks: async () => ({
      kind: "ok",
      status: 200,
      value: { ...page, seq: 0, blocks: [], next_before: null },
    }),
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await store.load();
  store.applyEvent(accepted);
  before.forEach((body, index) => store.applyEvent(at(20 + index, body)));
  store.applyEvent(at(30, { type: "run.dispatch_unknown", data: { reason: "server restarted" } }));

  return store;
}

function reconcile(store: TranscriptStore, outcome: ReconcileOutcome, after: EventBody[]): void {
  store.applyEvent(at(31, { type: "run.reconciled", data: { outcome, evidence: "from history" } }));
  after.forEach((body, index) => store.applyEvent(at(32 + index, body)));
}

function userStatus(store: TranscriptStore): string | undefined {
  const block = store.blocks.get(userId);

  return block?.kind === "user_text" ? block.status : undefined;
}

const NEVER_REACHED = "never reached the agent (checked its history)";

test("not_started stores the evidence and fails the command", async () => {
  const store = await crashed();

  reconcile(store, "not_started", [
    { type: "run.ended", data: { status: "failed", error: NEVER_REACHED } },
  ]);

  assert.deepEqual(store.recovery.forCommand(envelope.command_id ?? ""), {
    runId,
    outcome: "not_started",
    evidence: "from history",
  });
  assert.equal(userStatus(store), "failed");

  const status = store.blocks.get(runStatusBlockId(runId));

  assert.ok(status?.kind === "run_status");
  assert.deepEqual([status.status, status.error], ["failed", NEVER_REACHED]);
});

test("completed marks only the text recovered after the crash", async () => {
  const streamed = textBlockId(runId, 0);
  const recovered = textBlockId(runId, 1);
  const store = await crashed([
    { type: "run.started", data: { native_session_id: "s1", model: "m" } },
    { type: "run.text", data: { block_id: streamed, text: "Hel" } },
  ]);

  reconcile(store, "completed", [
    { type: "run.text", data: { block_id: recovered, text: "Hello." } },
    { type: "run.ended", data: { status: "completed", error: null } },
  ]);

  const block = store.blocks.get(recovered);

  assert.ok(block?.kind === "assistant_text");
  assert.equal(block.text, "Hello.");
  assert.equal(store.recovery.isRecovered(recovered), true);
  assert.equal(store.recovery.isRecovered(streamed), false);
  assert.equal(store.recovery.forCommand(envelope.command_id ?? "")?.outcome, "completed");
  assert.equal(userStatus(store), "completed");
});

test("interrupted ends the run as interrupted", async () => {
  const store = await crashed();

  reconcile(store, "interrupted", [
    { type: "run.ended", data: { status: "interrupted", error: null } },
  ]);

  const status = store.blocks.get(runStatusBlockId(runId));

  assert.equal(store.recovery.forCommand(envelope.command_id ?? "")?.outcome, "interrupted");
  assert.equal(userStatus(store), "interrupted");
  assert.ok(status?.kind === "run_status" && status.status === "interrupted");
});

test("unknown keeps dispatch_unknown and invents no run end", async () => {
  const store = await crashed();
  let notified = 0;

  store.recovery.subscribe(() => {
    notified += 1;
  });
  reconcile(store, "unknown", []);

  assert.equal(notified, 1);
  assert.equal(store.recovery.forCommand(envelope.command_id ?? "")?.evidence, "from history");
  assert.equal(userStatus(store), "dispatch_unknown");
  assert.equal(store.blocks.get(runStatusBlockId(runId)), undefined);
});

test("a replayed reconcile changes nothing", async () => {
  const store = await crashed();

  reconcile(store, "unknown", []);
  store.applyEvent(
    at(31, { type: "run.reconciled", data: { outcome: "completed", evidence: "stale" } }),
  );

  assert.equal(store.recovery.forCommand(envelope.command_id ?? "")?.outcome, "unknown");
});
