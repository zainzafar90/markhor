import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlock, readBlockPage, type Block } from "../../contract/run/block-contract.ts";
import {
  isRecoveredText,
  recoveredTextBlockId,
  runStatusBlockId,
  textBlockId,
} from "../../contract/run/block-ids.ts";
import { readEvent, type EventBody, type MarkhorEvent } from "../../contract/run/event-contract.ts";
import type {
  Reconciled,
  ReconcileOutcome,
} from "../../contract/conversation/reconcile-contract.ts";
import { createTranscriptStore, type TranscriptStore } from "../store/transcript-store.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function load(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

const accepted = readEvent(load("event-command-accepted.json"));
const { type: _type, data: _data, ...envelope } = readEvent(load("event-run-reconciled.json"));
const runId = envelope.run_id ?? "";
const userId = `cmd:${envelope.command_id ?? ""}`;
const page = readBlockPage(load("block-page.json"));

function at(seq: number, body: EventBody): MarkhorEvent {
  return { ...envelope, seq, ...body };
}

async function loaded(blocks: Block[]): Promise<TranscriptStore> {
  const store = createTranscriptStore(envelope.conversation_id ?? "", {
    getBlocks: async () => ({
      kind: "ok",
      status: 200,
      value: { ...page, seq: 0, blocks, next_before: null },
    }),
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await store.load();

  return store;
}

async function crashed(before: readonly EventBody[] = []): Promise<TranscriptStore> {
  const store = await loaded([]);

  store.applyEvent(accepted);
  before.forEach((body, index) => store.applyEvent(at(20 + index, body)));
  store.applyEvent(at(30, { type: "run.dispatch_unknown", data: { reason: "server restarted" } }));

  return store;
}

function reconcile(store: TranscriptStore, outcome: ReconcileOutcome, after: EventBody[]): void {
  store.applyEvent(at(31, { type: "run.reconciled", data: { outcome, evidence: "from history" } }));
  after.forEach((body, index) => store.applyEvent(at(32 + index, body)));
}

function user(store: TranscriptStore): { status: string; recovery: Reconciled | null } | undefined {
  const block = store.blocks.get(userId);

  return block?.kind === "user_text"
    ? { status: block.status, recovery: block.recovery }
    : undefined;
}

const NEVER_REACHED = "never reached the agent (checked its history)";

test("not_started keeps the note on the block and fails the command", async () => {
  const store = await crashed();

  reconcile(store, "not_started", [
    { type: "run.ended", data: { status: "failed", error: NEVER_REACHED } },
  ]);

  assert.deepEqual(user(store), {
    status: "failed",
    recovery: { outcome: "not_started", evidence: "from history" },
  });

  const status = store.blocks.get(runStatusBlockId(runId));

  assert.ok(status?.kind === "run_status");
  assert.deepEqual([status.status, status.error], ["failed", NEVER_REACHED]);
});

test("completed labels only the block with the recovered id", async () => {
  const streamed = textBlockId(runId, 0);
  const recovered = recoveredTextBlockId(runId);
  const store = await crashed([
    { type: "run.started", data: { native_session_id: "s1", model: "m" } },
    { type: "run.text", data: { block_id: streamed, text: "Hel" } },
  ]);

  reconcile(store, "completed", [
    { type: "run.text", data: { block_id: recovered, text: "Hello." } },
    { type: "run.ended", data: { status: "completed", error: null } },
  ]);

  const block = store.blocks.get(recovered);
  const early = store.blocks.get(streamed);

  assert.ok(block?.kind === "assistant_text" && early);
  assert.equal(block.text, "Hello.");
  assert.deepEqual([isRecoveredText(block), isRecoveredText(early)], [true, false]);
  assert.deepEqual(user(store)?.status, "completed");
  assert.equal(user(store)?.recovery?.outcome, "completed");
});

test("interrupted ends the run as interrupted", async () => {
  const store = await crashed();

  reconcile(store, "interrupted", [
    { type: "run.ended", data: { status: "interrupted", error: null } },
  ]);

  const status = store.blocks.get(runStatusBlockId(runId));

  assert.equal(user(store)?.recovery?.outcome, "interrupted");
  assert.equal(user(store)?.status, "interrupted");
  assert.ok(status?.kind === "run_status" && status.status === "interrupted");
});

test("unknown keeps dispatch_unknown and invents no run end", async () => {
  const store = await crashed();

  reconcile(store, "unknown", []);

  assert.deepEqual(user(store), {
    status: "dispatch_unknown",
    recovery: { outcome: "unknown", evidence: "from history" },
  });
  assert.equal(store.blocks.get(runStatusBlockId(runId)), undefined);
});

test("a replayed reconcile changes nothing", async () => {
  const store = await crashed();

  reconcile(store, "unknown", []);
  store.applyEvent(
    at(31, { type: "run.reconciled", data: { outcome: "completed", evidence: "stale" } }),
  );

  assert.equal(user(store)?.recovery?.outcome, "unknown");
});

test("cancelling an unknown run keeps a note that it may have run", async () => {
  const store = await crashed();

  store.applyEvent(at(31, { type: "command.resolved", data: { action: "cancel" } }));

  assert.deepEqual(user(store), {
    status: "cancelled",
    recovery: { outcome: "unknown", evidence: "its run was unknown when you cancelled" },
  });
});

test("cancelling keeps the evidence recovery already found", async () => {
  const store = await crashed();

  reconcile(store, "unknown", [{ type: "command.resolved", data: { action: "cancel" } }]);

  assert.deepEqual(user(store)?.recovery, { outcome: "unknown", evidence: "from history" });
});

test("a reloaded page brings the note without any live event", async () => {
  const block = readBlock(load("block-user-recovered.json"), "block");
  const store = await loaded([block]);

  assert.deepEqual(user(store)?.recovery, {
    outcome: "not_started",
    evidence: "the prompt is not in Claude's session history",
  });
});
