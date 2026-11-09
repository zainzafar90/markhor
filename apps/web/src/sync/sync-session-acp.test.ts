import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { StreamHandlers } from "../api/markhor-api.ts";
import { parseJsonText } from "../contract/contract-reader.ts";
import { readEvent } from "../contract/run/event-contract.ts";
import { createMockApi } from "../mock/mock-api.ts";
import { createSyncSession } from "./sync-session.ts";

const FIXTURE = new URL(
  "../../../../crates/contract/fixtures/event-run-started.json",
  import.meta.url,
);

test("an ACP run start rereads the environment without reconnecting", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  let handlers: StreamHandlers | null = null;
  let reads = 0;
  let streams = 0;
  const { streamEvents, getEnvironment } = api;

  api.streamEvents = (after, given) => {
    handlers = given;
    streams += 1;

    return streamEvents(after, given);
  };
  api.getEnvironment = (signal) => {
    reads += 1;

    return getEnvironment(signal);
  };

  const sync = createSyncSession({
    api,
    onCommandAccepted: () => {},
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await sync.connect();

  const environment = sync.snapshot().environment;

  assert.ok(handlers && environment);

  const raw = JSON.parse(readFileSync(FIXTURE, "utf8"));
  const body = JSON.stringify({
    ...raw,
    environment_id: environment.environment_id,
    journal_generation: environment.journal_generation,
    conversation_id: "01920000-0000-7000-8000-00000000c002",
    data: { native_session_id: "n", model: "m", harness: "acp", acp_agent: "hermes" },
  });
  const parsed = parseJsonText(readEvent, body);

  assert.ok(parsed.ok);

  const before = reads;

  (handlers as StreamHandlers).onEvent(parsed.value);
  await new Promise((resolve) => setTimeout(resolve, 20));

  assert.equal(reads, before + 1);
  assert.equal(streams, 1);
  sync.stop();
});
