import assert from "node:assert/strict";
import { test } from "node:test";

import type { AttachmentApi } from "../../attachments/attachment-api.ts";
import { createAttachmentStaging } from "../../attachments/attachment-staging.ts";
import { editStagingKey } from "../../attachments/staging/staging-key.ts";
import { fakeUploads } from "../../attachments/attachment-upload-kit.ts";
import { manualClock, memoryStorage, settle } from "../../send/send-test-kit.ts";

test("a file added in the edit tray uploads to the chat, not to the tray key", async () => {
  const server = fakeUploads();
  const chats: string[] = [];
  const api: AttachmentApi = {
    ...server.api,
    async createAttachment(chat, body) {
      chats.push(chat);

      return server.api.createAttachment(chat, body);
    },
    async removeAttachment() {
      return { kind: "unknown", reason: "not in this test" };
    },
    async copyAttachment() {
      return { kind: "unknown", reason: "not in this test" };
    },
    async attachmentBytes() {
      return { kind: "unknown", reason: "not in this test" };
    },
  };
  const staging = createAttachmentStaging({
    api,
    clock: manualClock(),
    storage: memoryStorage(),
    scope: "vps",
    now: () => 1,
  });
  const key = editStagingKey("chat-1", "block-1");

  staging.add(key, [new File([new Uint8Array(5)], "new.txt", { type: "text/plain" })]);

  for (let step = 0; step < 10; step += 1) {
    await settle();
  }

  assert.deepEqual(chats, ["chat-1"]);
  assert.equal(staging.tiles(key)[0]?.state.kind, "ready");
  assert.deepEqual(staging.tiles("chat-1"), []);
});
