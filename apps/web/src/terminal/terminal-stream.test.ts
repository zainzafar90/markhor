import assert from "node:assert/strict";
import { test } from "node:test";

import { encodeText } from "./terminal-base64.ts";
import { openTerminalStream, type TerminalStreamHandlers } from "./terminal-stream.ts";

const ID = "01920000-0000-7000-8000-00000000d101";

function sse(event: string, id: string | null, data: unknown): string {
  const idLine = id === null ? "" : `id: ${id}\n`;

  return `event: ${event}\n${idLine}data: ${JSON.stringify(data)}\n\n`;
}

function body(...records: string[]): Response {
  const stream = new ReadableStream<Uint8Array>({
    start(controller) {
      for (const record of records) {
        controller.enqueue(new TextEncoder().encode(record));
      }

      controller.close();
    },
  });

  return new Response(stream, { status: 200, headers: { "content-type": "text/event-stream" } });
}

type Seen = { log: string[]; urls: string[] };

function run(responses: Response[], overrides: Partial<TerminalStreamHandlers> = {}) {
  const seen: Seen = { log: [], urls: [] };
  const queue = [...responses];

  return new Promise<Seen>((resolve) => {
    const finish = (): void => resolve(seen);
    const stop = openTerminalStream({
      baseUrl: "http://x",
      token: () => "t",
      terminalId: ID,
      fetch: (input) => {
        seen.urls.push(String(input));
        const next = queue.shift();

        return next ? Promise.resolve(next) : Promise.reject(new Error("no more"));
      },
      sleep: () => Promise.resolve(),
      isOnline: () => true,
      handlers: {
        onWrite: (bytes) => seen.log.push(`write:${new TextDecoder().decode(bytes)}`),
        onReset: (bytes, dropped) =>
          seen.log.push(`reset:${new TextDecoder().decode(bytes)}:${dropped}`),
        onEnded: (end) => {
          seen.log.push(`ended:${end.reason}`);
          finish();
        },
        onState: (state) => seen.log.push(`state:${state}`),
        onGone: () => {
          seen.log.push("gone");
          finish();
        },
        onOff: () => {
          seen.log.push("off");
          finish();
        },
        onUnauthorized: () => seen.log.push("unauthorized"),
        onFailed: (message) => seen.log.push(`failed:${message}`),
        ...overrides,
      },
    });

    setTimeout(() => {
      stop();
      finish();
    }, 500);
  });
}

test("output and the end event reach the screen in order", async () => {
  const seen = await run([
    body(
      sse("output", "2", { offset: 0, data: encodeText("hi") }),
      sse("ended", null, { reason: "exited", exit_code: 0 }),
    ),
  ]);

  assert.deepEqual(
    seen.log.filter((line) => !line.startsWith("state:")),
    ["write:hi", "ended:exited"],
  );
});

test("a dropped connection resumes from the last offset instead of replaying", async () => {
  const seen = await run([
    body(sse("output", "2", { offset: 0, data: encodeText("hi") })),
    body(
      sse("output", "4", { offset: 2, data: encodeText("yo") }),
      sse("ended", null, { reason: "closed", exit_code: null }),
    ),
  ]);

  assert.match(seen.urls[0] ?? "", /after=0$/);
  assert.match(seen.urls[1] ?? "", /after=2$/);
  assert.ok(seen.log.includes("write:yo"));
});

test("a snapshot resets the screen and marks dropped output", async () => {
  const seen = await run([
    body(
      sse("snapshot", "9", { offset: 9, dropped: true, data: encodeText("screen") }),
      sse("ended", null, { reason: "idle", exit_code: null }),
    ),
  ]);

  assert.ok(seen.log.includes("reset:screen:true"));
});

test("a 404 means the terminal is gone and the stream stops without retrying", async () => {
  const seen = await run([new Response("{}", { status: 404 })]);

  assert.ok(seen.log.includes("gone"));
  assert.equal(seen.urls.length, 1);
});

test("a 403 reports the terminal as off for this device", async () => {
  const seen = await run([new Response("{}", { status: 403 })]);

  assert.ok(seen.log.includes("off"));
});

test("a gap in the offsets reconnects from the cursor so no output is skipped", async () => {
  const seen = await run([
    body(
      sse("output", "2", { offset: 0, data: encodeText("hi") }),
      sse("output", "103", { offset: 100, data: encodeText("zz") }),
    ),
    body(
      sse("output", "4", { offset: 2, data: encodeText("yo") }),
      sse("ended", null, { reason: "closed", exit_code: null }),
    ),
  ]);

  assert.ok(!seen.log.includes("write:zz"));
  assert.match(seen.urls[1] ?? "", /after=2$/);
});
