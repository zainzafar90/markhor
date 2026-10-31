import assert from "node:assert/strict";
import { test } from "node:test";

import type { Span } from "./project-search-highlight.ts";
import {
  createHighlightClient,
  type HighlightLink,
  type HighlightRequest,
} from "./project-search-highlight-client.ts";
import { parseInput } from "./project-search-queries.ts";

const query = parseInput({ raw: "(a+)+$", caseSensitive: false, wholeWord: false, regex: true });
const other = parseInput({ raw: "b+", caseSensitive: false, wholeWord: false, regex: true });
const MARKED: Span[] = [{ text: "a", match: true }];

function harness(timeoutMs = 20) {
  const sent: HighlightRequest[] = [];
  const state = { spawned: 0, terminated: 0, answer: (_id: number): void => {} };
  const client = createHighlightClient({
    timeoutMs,
    spawn(handlers): HighlightLink {
      state.spawned += 1;
      state.answer = (id) => handlers.onResponse({ id, spans: MARKED });

      return {
        send: (request) => sent.push(request),
        terminate: () => void (state.terminated += 1),
      };
    },
  });

  return { client, sent, state };
}

test("the pattern runs in the worker, never on the calling thread", async () => {
  const h = harness();
  const pending = h.client.spans("aaaa!", query);

  assert.equal(h.sent.length, 1);
  h.state.answer(h.sent[0]?.id ?? -1);
  assert.deepEqual(await pending, MARKED);
});

test("a pattern that never finishes is cut off and its line stays plain", async () => {
  const h = harness();

  assert.equal(await h.client.spans("aaaaaaaaaaaaaaaaaaaaaaaaa!", query), null);
  assert.equal(h.state.terminated, 1);
});

test("a pattern that hung once is not sent again, but another pattern gets a fresh worker", async () => {
  const h = harness();

  await h.client.spans("aaaa!", query);

  assert.equal(await h.client.spans("aaaa!", query), null);
  assert.equal(h.sent.length, 1);

  const next = h.client.spans("bbb", other);

  assert.equal(h.state.spawned, 2);
  h.state.answer(h.sent[1]?.id ?? -1);
  assert.deepEqual(await next, MARKED);
});

test("a worker that fails to start leaves the line plain", async () => {
  const client = createHighlightClient({
    timeoutMs: 20,
    spawn() {
      throw new Error("no workers here");
    },
  });

  assert.equal(await client.spans("a", query), null);
});

test("a stalled pattern does not discard a later, safe pattern's highlights", async (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const h = harness(1000);
  const stalled = h.client.spans("aaaa!", query);
  const safe = h.client.spans("bbb", other);

  context.mock.timers.tick(1000);
  assert.equal(await stalled, null);
  assert.equal(h.state.spawned, 2);
  assert.equal(h.sent.at(-1)?.text, "bbb", "the safe request moves to the new worker");

  h.state.answer(h.sent.at(-1)?.id ?? -1);
  assert.deepEqual(await safe, MARKED);
});

test("new requests do not extend a stalled worker's deadline", async (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const h = harness(1000);
  const stalled = h.client.spans("aaaa!", query);

  context.mock.timers.tick(600);
  void h.client.spans("bbb", other);
  context.mock.timers.tick(400);

  assert.equal(await stalled, null);
  assert.equal(h.state.terminated, 1, "cut off one second after it started");
});

test("a queued request gets its own full deadline once it starts running", async (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const h = harness(1000);
  const first = h.client.spans("aaaa", other);
  const second = h.client.spans("bbbb", query);

  context.mock.timers.tick(900);
  h.state.answer(h.sent[0]?.id ?? -1);
  assert.deepEqual(await first, MARKED);
  context.mock.timers.tick(900);
  assert.equal(h.state.terminated, 0, "the second request has had 900ms, not 1800ms");
  context.mock.timers.tick(100);
  assert.equal(await second, null);
});
