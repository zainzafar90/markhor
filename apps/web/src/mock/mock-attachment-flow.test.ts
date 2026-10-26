import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createAppSession } from "../app/app-session.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import { createMockApi } from "./mock-api.ts";

const clock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => setTimeout(run, ms / 100),
  clearTimeout: (handle: unknown) => clearTimeout(Number(handle)),
};

async function waitFor(check: () => boolean, label: string): Promise<void> {
  const deadline = Date.now() + 3_000;

  while (!check()) {
    assert.ok(Date.now() < deadline, `timed out waiting for ${label}`);
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

const PNG_HEAD = [
  0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52,
];

async function chat() {
  const api = createMockApi({ stepDelayMs: 1 });
  const app = createAppSession({
    environment: { key: "test", label: "Test", current: true },
    api,
    storage: memoryStorage(),
    clock,
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const conversationId = uuidV7();

  await app.sync.connect();
  assert.equal((await createConversation(api, conversationId, null)).kind, "created");

  return { api, app, conversationId, store: app.sync.view(conversationId) };
}

test("an image-only send uploads first, then the message carries the ref", async () => {
  const { api, app, conversationId, store } = await chat();
  const image = new File([new Uint8Array([...PNG_HEAD, 0, 0, 0, 4, 0, 0, 0, 3])], "", {
    type: "image/png",
  });

  app.staging.add(conversationId, [image]);
  await waitFor(() => app.staging.tiles(conversationId)[0]?.state.kind === "ready", "upload");

  const staged = app.staging.tiles(conversationId).map((each) => each.id);
  const tile = app.staging.take(conversationId, staged)[0];
  const environment = app.sync.snapshot().environment;

  assert.ok(tile && environment);
  assert.match(tile.name, /^image-\d+\.png$/);
  app.outbox.send(conversationId, "", environment.environment_id, null, {
    attachments: [tile.id],
    images_as_files: false,
  });
  await waitFor(() => store.blocks.order().length > 0, "user row");

  const row = store.blocks.get(store.blocks.order()[0] ?? "");

  assert.ok(row?.kind === "user_text");
  assert.deepEqual(
    row.attachments?.map((ref) => [ref.kind, ref.width, ref.height]),
    [["image", 4, 3]],
  );
  assert.equal(api.server.journal.uploads.get(tile.id)?.state, "claimed");
});

test("an image with an unreadable header goes up as a plain file", async () => {
  const { app, conversationId } = await chat();
  const fake = new File([new Uint8Array([...PNG_HEAD.slice(0, 8), 1, 2, 3])], "x.png", {
    type: "image/png",
  });

  app.staging.add(conversationId, [fake]);
  await waitFor(() => app.staging.tiles(conversationId)[0]?.state.kind !== "preparing", "prep");
  await waitFor(() => app.staging.tiles(conversationId)[0]?.state.kind !== "uploading", "upload");

  assert.equal(app.staging.tiles(conversationId)[0]?.state.kind, "ready");
  assert.equal(app.staging.tiles(conversationId)[0]?.kind, "file");
});
