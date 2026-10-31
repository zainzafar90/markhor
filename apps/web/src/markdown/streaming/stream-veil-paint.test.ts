import assert from "node:assert/strict";
import { test } from "node:test";

import type { VeilChunk } from "./stream-veil-math.ts";
import {
  advanceLit,
  clearLit,
  relitAfterChange,
  VEIL_STEPS,
  type Bucket,
} from "./stream-veil-paint.ts";

type Fake = { name: string };

type Counted = Bucket<Fake> & { ranges: Set<Fake>; adds: number; deletes: number };

function buckets(): Counted[] {
  return Array.from({ length: VEIL_STEPS }, () => {
    const ranges = new Set<Fake>();
    const bucket: Counted = {
      ranges,
      adds: 0,
      deletes: 0,
      add(range) {
        bucket.adds += 1;
        ranges.add(range);
      },
      delete(range) {
        bucket.deletes += 1;
        return ranges.delete(range);
      },
    };

    return bucket;
  });
}

function chunk(end: number, progress: number): VeilChunk {
  return { start: 0, end, durationMs: 400, progress, at: 0 };
}

function where(shown: readonly Counted[], range: Fake): number {
  return shown.findIndex((bucket) => bucket.ranges.has(range));
}

test("a fade moves its range only when its alpha step changes, not every frame", () => {
  const shown = buckets();
  const range = { name: "a" };
  let lit = relitAfterChange([], [chunk(4, 0)], 0, () => range, shown);

  for (let now = 1_000 / 60; lit.length > 0; now += 1_000 / 60) {
    lit = advanceLit(lit, now, shown);
  }

  const adds = shown.reduce((sum, bucket) => sum + bucket.adds, 0);
  const deletes = shown.reduce((sum, bucket) => sum + bucket.deletes, 0);

  assert.ok(adds <= VEIL_STEPS, `${adds} adds`);
  assert.equal(deletes, adds);
  assert.ok(shown.every((bucket) => bucket.ranges.size === 0));
});

test("identical text in new DOM nodes rebinds a running fade without restarting it", () => {
  const shown = buckets();
  const before = { name: "old" };
  const after = { name: "new" };
  const lit = relitAfterChange([], [chunk(4, 0.5)], 0, () => before, shown);
  const step = where(shown, before);
  const rebound = relitAfterChange(lit, [chunk(4, 0.5)], 0, () => after, shown);

  assert.equal(where(shown, before), -1);
  assert.equal(where(shown, after), step);
  assert.equal(rebound[0]?.chunk.progress, 0.5);
});

test("a fade wholly before the changed text keeps its range, so appends stay cheap", () => {
  const shown = buckets();
  const range = { name: "a" };
  const lit = relitAfterChange([], [chunk(4, 0)], 0, () => range, shown);
  let rebuilt = 0;
  const appended: VeilChunk = { start: 5, end: 9, durationMs: 400, progress: 0, at: 0 };

  relitAfterChange(
    lit,
    [chunk(4, 0), appended],
    5,
    () => {
      rebuilt += 1;
      return { name: "tail" };
    },
    shown,
  );
  assert.equal(rebuilt, 1);
  assert.equal(where(shown, range), 0);
});

test("stopping under reduced motion clears running fades at once, not after they finish", () => {
  const shown = buckets();
  const lit = relitAfterChange([], [chunk(4, 0.2)], 0, () => ({ name: "a" }), shown);

  clearLit(lit, shown);
  assert.ok(shown.every((bucket) => bucket.ranges.size === 0));
});
