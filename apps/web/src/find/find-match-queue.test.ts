import assert from "node:assert/strict";
import { test } from "node:test";

import { createMatchQueue, type MatchRequest } from "./find-match-queue.ts";

test("find sends indexing off-thread and resolves the matching request only", () => {
  const sent: MatchRequest[] = [];
  const queue = createMatchQueue((request) => sent.push(request));
  const first: number[] = [];
  const second: number[] = [];

  queue.request("hit ".repeat(100_000), /hit/giu, (spans) => first.push(spans.length));
  queue.request("other", /other/giu, (spans) => second.push(spans.length));

  assert.deepEqual(first, []);
  assert.deepEqual(second, []);
  assert.equal(sent[0]?.source, "hit");
  assert.equal(sent[0]?.text.length, 400_000);

  queue.receive({ id: 2, spans: [{ start: 0, end: 5 }] });

  assert.deepEqual(first, []);
  assert.deepEqual(second, [1]);

  queue.receive({ id: 1, spans: [{ start: 0, end: 3 }] });
  queue.receive({ id: 1, spans: [] });

  assert.deepEqual(first, [1]);
});
