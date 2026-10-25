import assert from "node:assert/strict";
import { test } from "node:test";

import type { UploadWait } from "../attachments/attachment-staging-restore.ts";
import { createOutbox } from "./send-outbox.ts";
import { sendStorageKey } from "./send-record.ts";
import {
  accepted,
  CONVERSATION,
  ENVIRONMENT,
  manualClock,
  memoryStorage,
  scriptedApi,
  settle,
} from "./send-test-kit.ts";

const IMAGE = "01920000-0000-7000-8000-0000000a7001";

function setup(replies: Parameters<typeof scriptedApi>[0]) {
  const api = scriptedApi(replies);
  const storage = memoryStorage();
  let release: ((wait: UploadWait) => void) | null = null;
  const asked: string[][] = [];
  const outbox = createOutbox({
    api,
    storage,
    clock: manualClock(),
    onUnauthorized: () => undefined,
    onRefresh: () => undefined,
    uploads: {
      wait: (ids) => {
        asked.push([...ids]);
        return new Promise((resolve) => {
          release = resolve;
        });
      },
    },
  });

  return { api, storage, outbox, asked, release: (wait: UploadWait) => release?.(wait) };
}

function state(outbox: ReturnType<typeof createOutbox>): string | undefined {
  const entry = outbox.entries()[0];

  return entry?.kind === "pending" ? entry.state.kind : undefined;
}

test("a send with files is saved, waits to upload, then posts the ids once", async () => {
  const { api, storage, outbox, asked, release } = setup([(body) => accepted(body, false)]);
  const extras = { attachments: [IMAGE], images_as_files: false };

  outbox.send(CONVERSATION, "", ENVIRONMENT, null, extras);
  await settle();

  assert.equal(state(outbox), "uploading");
  assert.equal(api.calls.length, 0);
  assert.equal(storage.items.size, 1);
  assert.deepEqual(asked, [[IMAGE]]);

  release({ kind: "ready" });
  await settle();

  assert.equal(api.calls.length, 1);
  assert.deepEqual(api.calls[0]?.attachments, [IMAGE]);
  assert.equal(api.calls[0]?.images_as_files, undefined);
  assert.equal(state(outbox), "accepted");
});

test("lost uploads stop the send and keep the record and its text", async () => {
  const { api, storage, outbox, release } = setup([]);

  outbox.send(CONVERSATION, "look", ENVIRONMENT, null, {
    attachments: [IMAGE],
    images_as_files: true,
  });
  await settle();
  release({ kind: "lost", ids: [IMAGE] });
  await settle();

  assert.equal(state(outbox), "upload_lost");
  assert.equal(api.calls.length, 0);
  assert.equal(storage.items.size, 1);
});

test("a record saved with files reloads with the same ids and flag", async () => {
  const { api, storage, outbox, release } = setup([(body) => accepted(body, true)]);
  const commandId = "01920000-0000-7000-8000-00000000a010";
  const record = {
    command_id: commandId,
    conversation_id: CONVERSATION,
    kind: "queue_next",
    text: "",
    model: null,
    attachments: [IMAGE],
    images_as_files: true,
  };

  storage.setItem(sendStorageKey(ENVIRONMENT, commandId), JSON.stringify(record));
  outbox.restore();
  await settle();
  release({ kind: "ready" });
  await settle();

  assert.equal(api.calls[0]?.command_id, commandId);
  assert.deepEqual(api.calls[0]?.attachments, [IMAGE]);
  assert.equal(api.calls[0]?.images_as_files, true);
});

test("a text-only send never waits for uploads", async () => {
  const { api, outbox, asked } = setup([(body) => accepted(body, false)]);

  outbox.send(CONVERSATION, "hi", ENVIRONMENT);
  await settle();

  assert.equal(api.calls.length, 1);
  assert.deepEqual(asked, []);
  assert.equal("attachments" in (api.calls[0] ?? {}), false);
});
