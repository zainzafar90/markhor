import assert from "node:assert/strict";
import { test } from "node:test";

import type { BackgroundTasksUpdate } from "../contract/background/background-tasks-contract.ts";
import { openEventStream } from "../api/event-stream.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";

function frame(data: unknown): string {
  return `event: conversation.background_tasks\ndata: ${JSON.stringify(data)}\n\n`;
}

async function streamOf(body: string): Promise<BackgroundTasksUpdate[]> {
  const seen: BackgroundTasksUpdate[] = [];
  const done = Promise.withResolvers<void>();
  const stop = openEventStream({
    baseUrl: "",
    token: () => null,
    after: 0,
    fetch: async () => {
      queueMicrotask(() => setTimeout(() => done.resolve(), 20));

      return new Response(body, { headers: { "Content-Type": "text/event-stream" } });
    },
    handlers: {
      batch: (apply) => apply(),
      onEvent: () => {},
      onBackgroundTasks: (update) => seen.push(update),
      onResync: () => {},
      onConnection: () => {},
      onUnauthorized: () => {},
    },
  });

  await done.promise;
  stop();

  return seen;
}

test("a live background tasks frame reaches its handler", async () => {
  const update = {
    conversation_id: CHAT,
    awake: true,
    tasks: [{ id: "a", kind: "command", description: "pnpm dev" }],
    total: 1,
  };

  const seen = await streamOf(frame(update));

  assert.equal(seen[0]?.total, 1);
  assert.equal(seen[0]?.tasks[0]?.description, "pnpm dev");
});

test("a malformed frame is dropped without a resync", async () => {
  const originalError = console.error;

  console.error = () => {};

  try {
    assert.deepEqual(await streamOf(frame({ conversation_id: CHAT })), []);
  } finally {
    console.error = originalError;
  }
});
