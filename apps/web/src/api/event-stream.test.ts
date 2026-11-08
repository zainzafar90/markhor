import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { openEventStream } from "./event-stream.ts";
import { createSseParser } from "./sse-parser.ts";
import type { ConnectionState } from "./stream-state.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

function fixtureText(name: string, seq: number): string {
  const event = JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));

  return JSON.stringify({ ...event, seq });
}

function streamOf(chunks: string[], keepOpen: boolean): ReadableStream<Uint8Array> {
  const encoder = new TextEncoder();

  return new ReadableStream({
    start(controller) {
      for (const chunk of chunks) {
        controller.enqueue(encoder.encode(chunk));
      }

      if (!keepOpen) {
        controller.close();
      }
    },
  });
}

test("sse parser splits records across chunks and line endings", () => {
  const parser = createSseParser();
  const first = parser.feed(": ping\r\nid: 7\r\nevent: run.text\r\ndata: a\r");
  const second = parser.feed("\ndata: b\r\n\r\n");

  assert.deepEqual(first, [{ kind: "comment", text: "ping" }]);
  assert.deepEqual(second, [{ kind: "message", id: "7", event: "run.text", data: "a\nb" }]);
});

test("sse parser reads the servers retry field and ignores a malformed one", () => {
  const parser = createSseParser();

  assert.deepEqual(parser.feed("retry: 2000\n\n"), [{ kind: "retry", ms: 2000 }]);
  assert.deepEqual(parser.feed("retry: soon\n\n"), []);
});

test("the delay before reconnecting follows the servers retry time and is reported", async () => {
  const sleeps: number[] = [];
  const states: Array<[ConnectionState, number | undefined]> = [];
  const { promise: done, resolve } = Promise.withResolvers<void>();
  let calls = 0;

  const stop = openEventStream({
    baseUrl: "http://markhor.test",
    token: () => null,
    fetch: async () => {
      calls += 1;

      return calls === 1
        ? new Response(streamOf(["retry: 3000\n\n"], false))
        : new Response(streamOf([], true));
    },
    after: 0,
    sleep: async (ms) => {
      sleeps.push(ms);
      resolve();
    },
    handlers: {
      onEvent: () => {},
      batch: (apply) => apply(),
      onResync: () => {},
      onConnection: (state, retryInMs) => states.push([state, retryInMs]),
      onUnauthorized: () => {},
    },
  });

  await done;
  stop();
  assert.deepEqual(sleeps.slice(0, 1), [3000]);
  assert.deepEqual(states.slice(0, 2), [
    ["connected", undefined],
    ["reconnecting", 3000],
  ]);
});

test("reconnect sends Last-Event-ID and heartbeats are ignored", async () => {
  const requests: Array<{ url: string; lastEventId: string | null; auth: string | null }> = [];
  const events: MarkhorEvent[] = [];
  const states: ConnectionState[] = [];
  const { promise: resynced, resolve: resolveResync } = Promise.withResolvers<string>();

  const fakeFetch: typeof fetch = async (input, init) => {
    const headers = new Headers(init?.headers);
    requests.push({
      url: String(input),
      lastEventId: headers.get("Last-Event-ID"),
      auth: headers.get("Authorization"),
    });

    if (requests.length === 1) {
      return new Response(
        streamOf(
          [
            ": heartbeat\n\n",
            `id: 5\nevent: run.text\ndata: ${fixtureText("event-run-text.json", 5)}\n\n`,
            "event: heartbeat\ndata: {}\n\n",
            `id: 6\ndata: ${fixtureText("event-run-reasoning.json", 6)}\n\n`,
          ],
          false,
        ),
      );
    }

    const resync = readFileSync(new URL("stream-resync-required.json", FIXTURES), "utf8");

    return new Response(
      streamOf([`event: resync_required\ndata: ${JSON.stringify(JSON.parse(resync))}\n\n`], true),
    );
  };

  const stop = openEventStream({
    baseUrl: "http://markhor.test",
    token: () => "secret",
    fetch: fakeFetch,
    after: 4,
    sleep: async () => {},
    handlers: {
      onEvent: (event) => events.push(event),
      batch: (apply) => apply(),
      onResync: (reason) => resolveResync(reason),
      onConnection: (state) => states.push(state),
      onUnauthorized: () => assert.fail("unexpected 401"),
    },
  });

  assert.equal(await resynced, "journal generation changed");
  stop();

  assert.deepEqual(
    events.map((event) => event.seq),
    [5, 6],
  );
  assert.equal(requests[0]?.url, "http://markhor.test/v1/events?after=4");
  assert.equal(requests[0]?.lastEventId, null);
  assert.equal(requests[0]?.auth, "Bearer secret");
  assert.equal(requests[1]?.url, "http://markhor.test/v1/events?after=6");
  assert.equal(requests[1]?.lastEventId, "6");
  assert.deepEqual(states, ["connected", "reconnecting", "connected"]);
});

test("a 401 stream stops and reports unauthorized", async () => {
  let calls = 0;
  const unauthorized = new Promise<void>((resolve) => {
    openEventStream({
      baseUrl: "",
      token: () => null,
      fetch: async () => {
        calls += 1;
        return new Response("{}", { status: 401 });
      },
      after: 0,
      sleep: async () => {},
      handlers: {
        onEvent: () => {},
        batch: (apply) => apply(),
        onResync: () => {},
        onConnection: () => {},
        onUnauthorized: resolve,
      },
    });
  });

  await unauthorized;
  await new Promise((resolve) => setTimeout(resolve, 5));
  assert.equal(calls, 1);
});
