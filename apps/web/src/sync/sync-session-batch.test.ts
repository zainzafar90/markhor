import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { StreamHandlers } from "../api/markhor-api.ts";
import { readEvent } from "../contract/run/event-contract.ts";
import { parseJsonText } from "../contract/contract-reader.ts";
import { createMockApi } from "../mock/mock-api.ts";
import { fillerTurns, seedConversation } from "../mock/mock-seed.ts";
import { createSyncSession } from "./sync-session.ts";

const FIXTURE = new URL(
  "../../../../crates/contract/fixtures/event-run-text.json",
  import.meta.url,
);

async function viewedSession() {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = seedConversation(api, "Chat", fillerTurns(2));
  let handlers: StreamHandlers | null = null;
  const streamEvents = api.streamEvents;

  api.streamEvents = (after, given) => {
    handlers = given;

    return streamEvents(after, given);
  };

  const sync = createSyncSession({
    api,
    onCommandAccepted: () => {},
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const store = sync.view(id);

  await sync.connect();
  await new Promise((resolve) => setTimeout(resolve, 20));

  const environment = sync.snapshot().environment;

  assert.ok(handlers && environment);

  const textEvent = (offset: number, text: string) => {
    const raw = JSON.parse(readFileSync(FIXTURE, "utf8"));
    const body = JSON.stringify({
      ...raw,
      environment_id: environment.environment_id,
      journal_generation: environment.journal_generation,
      conversation_id: id,
      seq: store.appliedSeq() + offset,
      data: { block_id: "txt:batch:0", text },
    });
    const parsed = parseJsonText(readEvent, body);

    assert.ok(parsed.ok);

    return parsed.value;
  };

  return { handlers: handlers as StreamHandlers, store, textEvent, stop: sync.stop };
}

test("events applied in a batch tell the chat's readers once, and the text is whole", async () => {
  const { handlers, store, textEvent, stop } = await viewedSession();
  let heard = 0;

  store.blocks.subscribeAny(() => (heard += 1));
  handlers.batch(() => {
    handlers.onEvent(textEvent(1, "one "));
    handlers.onEvent(textEvent(2, "two "));
    handlers.onEvent(textEvent(3, "three"));
  });

  const block = store.blocks.get("txt:batch:0");

  assert.equal(heard, 1);
  assert.ok(block?.kind === "assistant_text");
  assert.equal(block.text, "one two three");
  stop();
});

test("a lone event outside a batch still tells readers at once", async () => {
  const { handlers, store, textEvent, stop } = await viewedSession();
  let heard = 0;

  store.blocks.subscribeAny(() => (heard += 1));
  handlers.onEvent(textEvent(1, "one "));
  handlers.onEvent(textEvent(2, "two"));
  assert.equal(heard, 2);
  stop();
});
