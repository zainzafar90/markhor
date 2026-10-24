import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlockPage, type Block, type BlockPage } from "../contract/block-contract.ts";
import { readEvent, type ZenroEvent } from "../contract/event-contract.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import { createTranscriptStore, type TranscriptStore } from "./transcript-store.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

const eventFiles = readdirSync(FIXTURES).filter((name) => name.startsWith("event-"));
const events = eventFiles
  .map((name) => readEvent(fixture(name)))
  .toSorted((left, right) => left.seq - right.seq);
const finalPage = readBlockPage(fixture("block-page.json"));

function emptyPage(): BlockPage {
  return { ...finalPage, seq: 0, blocks: [], next_before: null };
}

async function readyStore(
  page: BlockPage,
  texts: Record<string, string>,
): Promise<TranscriptStore> {
  const store = createTranscriptStore(finalPage.blocks[0]?.run_id ?? "", {
    getBlocks: async (): Promise<ApiResult<BlockPage>> => ({
      kind: "ok",
      status: 200,
      value: page,
    }),
    textFor: (commandId) => texts[commandId] ?? null,
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await store.load();
  return store;
}

function withoutOrdinal(block: Block | undefined): Omit<Block, "ordinal"> | undefined {
  if (!block) {
    return undefined;
  }

  const { ordinal: _ordinal, ...rest } = block;
  return rest;
}

function snapshot(store: TranscriptStore): Array<Omit<Block, "ordinal"> | undefined> {
  return store.blocks
    .order()
    .map((id) => withoutOrdinal(store.blocks.get(id)))
    .toSorted((left, right) => (left?.block_id ?? "").localeCompare(right?.block_id ?? ""));
}

const userText = { "01920000-0000-7000-8000-00000000a001": "Say hi in one word." };
const ended = events.filter((event) => event.type !== "run.dispatch_unknown");

test("folding every event fixture yields the server's blocks", async () => {
  assert.equal(events.length, eventFiles.length);
  assert.ok(events.length >= 13);

  const store = await readyStore(emptyPage(), userText);
  ended.forEach(store.applyEvent);

  const expected = [...finalPage.blocks]
    .map(withoutOrdinal)
    .toSorted((left, right) => (left?.block_id ?? "").localeCompare(right?.block_id ?? ""));

  assert.deepEqual(snapshot(store), expected);
  assert.equal(store.appliedSeq(), 12);
});

test("folding is idempotent by seq", async () => {
  const store = await readyStore(emptyPage(), userText);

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
  const store = await readyStore(emptyPage(), userText);
  const [accepted, unknown] = [
    events.find((event) => event.type === "command.accepted"),
    events.find((event) => event.type === "run.dispatch_unknown"),
  ];

  assert.ok(accepted && unknown);
  store.applyEvent(accepted);
  store.applyEvent(unknown);

  const user = store.blocks.get("cmd:01920000-0000-7000-8000-00000000a001");
  assert.ok(user?.kind === "user_text");
  assert.equal(user.status, "dispatch_unknown");
  assert.equal(store.blocks.get("run:01920000-0000-7000-8000-00000000b001"), undefined);
});

test("events at or before the page seq are ignored", async () => {
  const store = await readyStore(finalPage, {});
  const before = snapshot(store);

  events.filter((event) => event.seq <= finalPage.seq).forEach(store.applyEvent);
  assert.deepEqual(snapshot(store), before);
});

test("events arriving while the page loads are buffered and applied after it", async () => {
  const page = Promise.withResolvers<ApiResult<BlockPage>>();
  const store = createTranscriptStore("c", {
    getBlocks: () => page.promise,
    textFor: () => null,
    onUnauthorized: () => {},
  });
  const loading = store.load();
  const textEvent = events.find(
    (event): event is Extract<ZenroEvent, { type: "run.text" | "run.reasoning" }> =>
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

test("a foreign accepted command gets its text from the newest page", async () => {
  const page = { ...emptyPage(), seq: 1 };
  let calls = 0;
  const store = createTranscriptStore("c", {
    getBlocks: async (): Promise<ApiResult<BlockPage>> => {
      calls += 1;
      return { kind: "ok", status: 200, value: calls === 1 ? page : finalPage };
    },
    textFor: () => null,
    onUnauthorized: () => {},
  });
  const accepted = events.find((event): event is ZenroEvent => event.type === "command.accepted");

  await store.load();
  assert.ok(accepted);
  store.applyEvent(accepted);
  await new Promise((resolve) => setTimeout(resolve, 0));

  const user = store.blocks.get("cmd:01920000-0000-7000-8000-00000000a001");
  assert.ok(user?.kind === "user_text");
  assert.equal(user.text, "Say hi in one word.");
});
