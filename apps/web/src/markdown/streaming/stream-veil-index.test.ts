import assert from "node:assert/strict";
import { test } from "node:test";

import { emptyIndex, pointAt, spliceTail, stableCount } from "./stream-veil-index.ts";

type FakeText = { data: string };

test("a one-character append rereads only the changed tail, not the whole response", () => {
  const nodes: FakeText[] = Array.from({ length: 10_000 }, () => ({ data: "x" }));
  const index = emptyIndex<FakeText>();
  const last = nodes[9_999];

  assert.ok(last);
  spliceTail(index, 0, nodes);
  last.data = "xy";

  let checks = 0;
  const keep = stableCount(index.nodes, (node) => {
    checks += 1;
    return node !== last;
  });
  const change = spliceTail(index, keep, [last]);

  assert.equal(checks, 2);
  assert.deepEqual(change, { from: 9_999, before: "x", after: "xy" });
  assert.equal(index.length, 10_001);
});

test("offsets resolve to the node holding them, so ranges land on the right text", () => {
  const index = emptyIndex<FakeText>();
  const [a, b] = [{ data: "abc" }, { data: "de" }];

  spliceTail(index, 0, [a, b]);
  assert.deepEqual(pointAt(index, 1), [a, 1]);
  assert.deepEqual(pointAt(index, 4), [b, 1]);
  assert.deepEqual(pointAt(index, 9), [b, 2]);
  assert.equal(pointAt(emptyIndex<FakeText>(), 0), null);
});
