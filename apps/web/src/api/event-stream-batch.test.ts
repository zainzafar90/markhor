import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { openEventStream } from "./event-stream.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

function record(seq: number): string {
  const event = JSON.parse(readFileSync(new URL("event-run-text.json", FIXTURES), "utf8"));

  return `id: ${seq}\ndata: ${JSON.stringify({ ...event, seq })}\n\n`;
}

function chunked(chunks: string[]): ReadableStream<Uint8Array> {
  const encoder = new TextEncoder();

  return new ReadableStream({
    start(controller) {
      chunks.forEach((chunk) => controller.enqueue(encoder.encode(chunk)));
      controller.close();
    },
  });
}

test("records that arrive in one chunk apply as one batch; a lone record does not", async () => {
  const log: string[] = [];
  const { promise: done, resolve } = Promise.withResolvers<void>();
  const stop = openEventStream({
    baseUrl: "",
    token: () => null,
    fetch: async () => new Response(chunked([record(5) + record(6) + record(7), record(8)])),
    after: 4,
    sleep: () => new Promise(() => {}),
    handlers: {
      onEvent: (event) => {
        log.push(`event ${event.seq}`);

        if (event.seq === 8) {
          resolve();
        }
      },
      batch: (apply) => {
        log.push("batch start");

        const result = apply();

        log.push("batch end");

        return result;
      },
      onResync: () => assert.fail("unexpected resync"),
      onConnection: () => {},
      onUnauthorized: () => assert.fail("unexpected 401"),
    },
  });

  await done;
  stop();
  assert.deepEqual(log, ["batch start", "event 5", "event 6", "event 7", "batch end", "event 8"]);
});

test("a resync in the middle of a batch still ends the stream", async () => {
  const { promise: resynced, resolve } = Promise.withResolvers<string>();
  const stop = openEventStream({
    baseUrl: "",
    token: () => null,
    fetch: async () =>
      new Response(
        chunked([record(5) + `event: resync_required\ndata: ${resyncBody()}\n\n` + record(6)]),
      ),
    after: 4,
    sleep: () => new Promise(() => {}),
    handlers: {
      onEvent: () => {},
      batch: (apply) => apply(),
      onResync: resolve,
      onConnection: () => {},
      onUnauthorized: () => assert.fail("unexpected 401"),
    },
  });

  assert.equal(await resynced, "journal generation changed");
  stop();
});

function resyncBody(): string {
  const body = readFileSync(new URL("stream-resync-required.json", FIXTURES), "utf8");

  return JSON.stringify(JSON.parse(body));
}
