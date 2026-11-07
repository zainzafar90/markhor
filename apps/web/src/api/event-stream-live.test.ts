import assert from "node:assert/strict";
import { test } from "node:test";

import { openEventStream } from "./event-stream.ts";

const RUN = "01a1b556-d754-7eae-8415-6785086cbf55";

function body(chunks: string[]): ReadableStream<Uint8Array> {
  const encoder = new TextEncoder();

  return new ReadableStream({
    start(controller) {
      chunks.forEach((chunk) => controller.enqueue(encoder.encode(chunk)));
    },
  });
}

test("live frames reach the handler without moving the cursor", async () => {
  const frames: unknown[] = [];
  const { promise: done, resolve } = Promise.withResolvers<void>();
  const frame = JSON.stringify({ run_id: RUN, tool_id: "t", text: "hi\n" });
  const stop = openEventStream({
    baseUrl: "",
    token: () => null,
    fetch: async () =>
      new Response(
        body([
          `event: tool.output_tail\ndata: ${frame}\n\n`,
          `event: tool.output\ndata: ${frame}\n\n`,
          `event: tool.output\ndata: {"bad":1}\n\n`,
        ]),
      ),
    after: 0,
    sleep: async () => {},
    handlers: {
      onEvent: () => assert.fail("not a journal event"),
      onToolOutput: (got) => {
        frames.push(got);

        if (frames.length === 2) {
          resolve();
        }
      },
      batch: (apply) => apply(),
      onResync: () => assert.fail("a bad live frame must not resync"),
      onConnection: () => {},
      onUnauthorized: () => {},
    },
  });

  await done;
  stop();

  assert.deepEqual(frames, [
    { run_id: RUN, tool_id: "t", text: "hi\n", replace: true },
    { run_id: RUN, tool_id: "t", text: "hi\n", replace: false },
  ]);
});
