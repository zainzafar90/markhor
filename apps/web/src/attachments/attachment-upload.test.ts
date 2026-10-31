import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_CHUNK_BYTES } from "../contract/workspace/attachment-contract.ts";
import { CONVERSATION, manualClock, settle } from "../send/send-test-kit.ts";
import { fakeUploads, type Fault } from "./attachment-upload-kit.ts";
import { uploadAttachment, type UploadEnd } from "./attachment-upload.ts";

const ID = "01920000-0000-7000-8000-0000000a7001";
const SIZE = MAX_CHUNK_BYTES * 2 + 10;

async function upload(faults: Array<Fault | undefined> = [], cancelAt = Infinity) {
  const server = fakeUploads(faults);
  const clock = manualClock();
  const progress: number[] = [];
  let cancelled = false;
  const pending = uploadAttachment(
    { api: server.api, clock },
    {
      conversationId: CONVERSATION,
      body: { attachment_id: ID, name: "a.bin", mime: "application/zip", kind: "file", size: SIZE },
      blob: new Blob([new Uint8Array(SIZE)]),
    },
    {
      cancelled: () => cancelled,
      progress: (sent) => {
        progress.push(sent);
        cancelled = progress.length >= cancelAt;
      },
      waiting: () => undefined,
    },
  );

  for (let step = 0; step < 20; step += 1) {
    await settle();
    await clock.advance(30_000);
  }

  const end: UploadEnd = await pending;

  return { end, log: server.log, progress, received: server.received() };
}

test("a file goes up in 4 MiB chunks, one after another, then is ready", async () => {
  const { end, log, progress } = await upload();

  assert.deepEqual(end, { kind: "ready" });
  assert.deepEqual(log, ["create", "put:0:4194304", "put:4194304:4194304", "put:8388608:10"]);
  assert.deepEqual(progress, [0, MAX_CHUNK_BYTES, 2 * MAX_CHUNK_BYTES, SIZE]);
});

test("a lost reply resumes from the bytes the server says it has", async () => {
  const { end, log } = await upload(["lost_reply"]);

  assert.deepEqual(end, { kind: "ready" });
  assert.deepEqual(log.slice(0, 4), ["create", "put:0:4194304", "status", "put:4194304:4194304"]);
});

test("a network failure retries the same chunk with the same id", async () => {
  const { end, log } = await upload(["unknown"]);

  assert.deepEqual(end, { kind: "ready" });
  assert.deepEqual(log.slice(0, 4), ["create", "put:0:4194304", "status", "put:0:4194304"]);
});

test("a wrong offset reads the status and resumes from received", async () => {
  const { end, log } = await upload([undefined, "rewound"]);

  assert.deepEqual(end, { kind: "ready" });
  assert.deepEqual(log.slice(1, 5), [
    "put:0:4194304",
    "put:4194304:4194304",
    "status",
    "put:0:4194304",
  ]);
});

test("a refused chunk with no progress fails instead of looping", async () => {
  const { end, log } = await upload(["refused"]);

  assert.equal(end.kind, "failed");
  assert.deepEqual(log, ["create", "put:0:4194304", "status"]);
});

test("bytes that are not an image fail the tile with the server reason", async () => {
  const { end } = await upload(["bad_image"]);

  assert.equal(end.kind, "failed");
});

test("removing the tile stops the upload between chunks", async () => {
  const { end, log } = await upload([], 2);

  assert.deepEqual(end, { kind: "cancelled" });
  assert.deepEqual(log, ["create", "put:0:4194304"]);
});
