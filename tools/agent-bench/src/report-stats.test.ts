import assert from "node:assert/strict";
import { test } from "node:test";

import { bootstrapTasks, geometricMeanRatio, ratio, seededRandom } from "./report-stats.ts";

function sumOf(items: number[]): number {
  return items.reduce((total, item) => total + item, 0);
}

function average(items: number[]): number {
  return sumOf(items) / items.length;
}

test("the seeded generator repeats and stays in [0, 1)", () => {
  const first = seededRandom(7);
  const second = seededRandom(7);
  const values = Array.from({ length: 1_000 }, () => first());

  assert.deepEqual(
    values.slice(0, 5),
    Array.from({ length: 5 }, () => second()),
  );
  assert.ok(values.every((value) => value >= 0 && value < 1));
  assert.notDeepEqual(values.slice(0, 5), Array.from({ length: 5 }, seededRandom(8)));
});

test("ratio is undefined over zero unless the top is positive", () => {
  assert.equal(ratio(1, 2), 0.5);
  assert.equal(ratio(1, 0), Number.POSITIVE_INFINITY);
  assert.ok(Number.isNaN(ratio(0, 0)));
});

test("identical tasks give a point interval", () => {
  const byTask = new Map(["a", "b", "c"].map((task) => [task, [2]]));
  const estimate = bootstrapTasks(byTask, sumOf, 500, 1);

  assert.ok(estimate !== null);
  assert.equal(estimate.estimate, 6);
  assert.equal(estimate.low, 6);
  assert.equal(estimate.high, 6);
  assert.equal(estimate.tasks, 3);
  assert.equal(estimate.items, 3);
});

test("the interval covers the estimate and is reproducible", () => {
  const byTask = new Map([
    ["a", [0.5, 0.6]],
    ["b", [1.2]],
    ["c", [0.8]],
    ["d", [0.9, 1.0]],
  ]);
  const first = bootstrapTasks(byTask, average, 2_000, 42);
  const second = bootstrapTasks(byTask, average, 2_000, 42);

  assert.deepEqual(first, second);
  assert.ok(first !== null && first.low <= first.estimate && first.estimate <= first.high);
  assert.ok(first.low >= 0.5 && first.high <= 1.2);
});

test("resampling keeps a task's repeats together", () => {
  /* one task, so every resample is the same set */
  const estimate = bootstrapTasks(new Map([["a", [1, 3]]]), sumOf, 200, 3);

  assert.ok(estimate !== null && estimate.low === 4 && estimate.high === 4);
});

test("undefined samples are dropped and counted", () => {
  const byTask = new Map([
    ["a", [0]],
    ["b", [1]],
  ]);
  const estimate = bootstrapTasks(byTask, (items) => ratio(sumOf(items), sumOf(items)), 400, 9);

  assert.ok(estimate !== null && estimate.droppedSamples > 0 && estimate.estimate === 1);
});

test("no items means no estimate", () => {
  assert.equal(bootstrapTasks(new Map(), sumOf, 100, 1), null);
});

test("the geometric mean view skips zero pairs", () => {
  const value = geometricMeanRatio([
    { arm: 1, baseline: 4 },
    { arm: 4, baseline: 1 },
    { arm: 0, baseline: 1 },
  ]);

  assert.ok(Math.abs(value - 1) < 1e-12);
});
