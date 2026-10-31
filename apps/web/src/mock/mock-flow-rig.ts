import assert from "node:assert/strict";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createAppSession, type AppSession } from "../app/app-session.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";

/* real timers, retries scaled down 100x */
const fastClock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => setTimeout(run, ms / 100),
  clearTimeout: (handle: unknown) => clearTimeout(handle as ReturnType<typeof setTimeout>),
};

export async function waitFor(
  check: () => boolean,
  label: string,
  timeoutMs = 3_000,
): Promise<void> {
  const deadline = Date.now() + timeoutMs;

  while (!check()) {
    if (Date.now() > deadline) {
      assert.fail(`timed out waiting for ${label}`);
    }

    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

export async function start(): Promise<{
  api: MockApi;
  app: AppSession;
  conversationId: string;
  store: TranscriptStore;
}> {
  const api = createMockApi({ stepDelayMs: 1 });
  const app = createAppSession({
    environment: { key: "test", label: "Test", current: true },
    api,
    storage: memoryStorage(),
    clock: fastClock,
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const conversationId = uuidV7();

  await app.sync.connect();

  const created = await createConversation(api, conversationId, null);
  assert.equal(created.kind, "created");

  const store = app.sync.view(conversationId);
  await waitFor(() => store.phase().kind === "ready", "transcript ready");

  return { api, app, conversationId, store };
}

export function environmentId(app: AppSession): string {
  const environment = app.sync.snapshot().environment;
  assert.ok(environment);
  return environment.environment_id;
}

export function runStatuses(store: TranscriptStore): string[] {
  return store.blocks.order().flatMap((id) => {
    const block = store.blocks.get(id);
    return block?.kind === "run_status" ? [block.status] : [];
  });
}
