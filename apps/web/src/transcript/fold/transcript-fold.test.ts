import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { test } from "node:test";

import {
  readBlock,
  readBlockPage,
  type Block,
  type BlockPage,
} from "../../contract/run/block-contract.ts";
import { readEvent, type MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { ApiResult } from "../../api/api-result.ts";
import { createTranscriptStore, type TranscriptStore } from "../store/transcript-store.ts";
import { fixture, FIXTURES, withoutOrdinal } from "./transcript-fold-fixture.ts";

const eventFiles = readdirSync(FIXTURES).filter((name) => name.startsWith("event-"));
const events = eventFiles
  .map((name) => readEvent(fixture(name)))
  .toSorted((left, right) => left.seq - right.seq);
const finalPage = readBlockPage(fixture("block-page.json"));
const approvalBlock = readBlock(fixture("block-approval.json"), "block");
const questionBlock = readBlock(fixture("block-question.json"), "block");

function emptyPage(): BlockPage {
  return { ...finalPage, seq: 0, blocks: [], next_before: null };
}

async function readyStore(page: BlockPage): Promise<TranscriptStore> {
  const store = createTranscriptStore(finalPage.blocks[0]?.run_id ?? "", {
    getBlocks: async (): Promise<ApiResult<BlockPage>> => ({
      kind: "ok",
      status: 200,
      value: page,
    }),
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await store.load();
  return store;
}

function snapshot(store: TranscriptStore): Array<Omit<Block, "ordinal"> | undefined> {
  return store.blocks
    .order()
    .map((id) => withoutOrdinal(store.blocks.get(id)))
    .toSorted((left, right) => (left?.block_id ?? "").localeCompare(right?.block_id ?? ""));
}

/* not in the page; imports test themselves */
const SKIPPED = new Set<string>([
  "run.dispatch_unknown",
  "run.reconciled",
  "run.compacted",
  "run.handoff",
  "conversation.message_imported",
  "command.promoted",
  "conversation.parked_reply",
  "conversation.parked_tool",
]);
const ended = events.filter((event) => !SKIPPED.has(event.type) && event.conversation_id !== null);
const lastSeq = Math.max(...ended.map((event) => event.seq));

test("folding every event fixture yields server blocks and the folder divider", async () => {
  assert.equal(events.length, eventFiles.length);
  assert.ok(events.length >= 13);

  const store = await readyStore(emptyPage());
  ended.forEach(store.applyEvent);

  assert.ok(approvalBlock.kind === "approval" && questionBlock.kind === "question");

  const answered = byType("run.question_answered");
  assert.ok(answered.type === "run.question_answered");

  const moved = byType("conversation.folder_changed");
  assert.ok(moved.type === "conversation.folder_changed");

  const started = byType("run.started");
  assert.ok(started.type === "run.started" && started.data.harness !== undefined);

  const ranBy = { harness: started.data.harness, model: started.data.model };
  const expected = [
    ...finalPage.blocks.map((block) =>
      block.kind === "user_text" ? { ...block, ran_by: ranBy } : block,
    ),
    { ...approvalBlock, status: "allowed" as const },
    { ...questionBlock, status: "answered" as const, answers: answered.data.answers },
    {
      block_id: `folder:${moved.seq}`,
      ordinal: 0,
      command_id: null,
      run_id: null,
      kind: "notice" as const,
      text: `Moved from ${moved.data.previous_cwd} to ${moved.data.cwd}`,
    },
  ]
    .map(withoutOrdinal)
    .toSorted((left, right) => (left?.block_id ?? "").localeCompare(right?.block_id ?? ""));

  assert.deepEqual(snapshot(store), expected);
  assert.equal(store.appliedSeq(), lastSeq);
});

test("folding is idempotent by seq", async () => {
  const store = await readyStore(emptyPage());

  ended.forEach(store.applyEvent);
  const once = snapshot(store);
  ended.forEach(store.applyEvent);

  assert.deepEqual(snapshot(store), once);
  assert.equal(
    store.blocks.get("txt:01920000-0000-7000-8000-00000000b001:0")?.kind,
    "assistant_text",
  );
});

test("dispatch_unknown marks the command and never invents a run end", async () => {
  const store = await readyStore(emptyPage());
  store.applyEvent(byType("command.accepted"));
  store.applyEvent(byType("run.dispatch_unknown"));

  const user = store.blocks.get("cmd:01920000-0000-7000-8000-00000000a001");
  assert.ok(user?.kind === "user_text");
  assert.equal(user.status, "dispatch_unknown");
  assert.equal(store.blocks.get("run:01920000-0000-7000-8000-00000000b001"), undefined);
});

test("events at or before the page seq are ignored", async () => {
  const store = await readyStore(finalPage);
  const before = snapshot(store);

  events.filter((event) => event.seq <= finalPage.seq).forEach(store.applyEvent);
  assert.deepEqual(snapshot(store), before);
});

test("events arriving while the page loads are buffered and applied after it", async () => {
  const page = Promise.withResolvers<ApiResult<BlockPage>>();
  const store = createTranscriptStore("c", {
    getBlocks: () => page.promise,
    onUnauthorized: () => {},
  });
  const loading = store.load();
  const textEvent = events.find(
    (event): event is Extract<MarkhorEvent, { type: "run.text" | "run.reasoning" }> =>
      event.type === "run.text",
  );

  assert.ok(textEvent);
  store.applyEvent(textEvent);
  store.applyEvent({ ...textEvent, seq: 20, data: { ...textEvent.data, text: " there" } });
  page.resolve({ kind: "ok", status: 200, value: finalPage });
  await loading;

  const text = store.blocks.get(textEvent.data.block_id);
  assert.ok(text?.kind === "assistant_text");
  assert.equal(text.text, "Hi there");
  assert.equal(store.appliedSeq(), 20);
});

test("an accepted command from another device carries its own text", async () => {
  const store = await readyStore({ ...emptyPage(), seq: 1 });
  const accepted = events.find((event): event is MarkhorEvent => event.type === "command.accepted");

  assert.ok(accepted);
  store.applyEvent(accepted);

  const user = store.blocks.get("cmd:01920000-0000-7000-8000-00000000a001");
  assert.ok(user?.kind === "user_text");
  assert.equal(user.text, "Say hi in one word.");
});

function byType(type: MarkhorEvent["type"]): MarkhorEvent {
  const found = events.find((event) => event.type === type);
  assert.ok(found);
  return found;
}

test("an approval request adds a pending block that its resolution updates", async () => {
  const store = await readyStore(emptyPage());

  const opening: Array<MarkhorEvent["type"]> = ["command.accepted", "run.started", "run.text"];

  opening.forEach((type) => store.applyEvent(byType(type)));

  const ordinal = store.blocks.nextOrdinal();
  store.applyEvent(byType("run.approval_requested"));

  const pending = store.blocks.get(approvalBlock.block_id);
  assert.deepEqual(pending, { ...approvalBlock, ordinal });
  assert.equal(store.blocks.newestAwaiting(), approvalBlock.block_id);

  store.applyEvent(byType("run.approval_resolved"));

  const resolved = store.blocks.get(approvalBlock.block_id);
  const user = store.blocks.get("cmd:01920000-0000-7000-8000-00000000a001");
  assert.ok(resolved?.kind === "approval" && user?.kind === "user_text");
  assert.equal(resolved.status, "allowed");
  assert.equal(user.status, "running");
  assert.equal(store.blocks.newestAwaiting(), null);
});
