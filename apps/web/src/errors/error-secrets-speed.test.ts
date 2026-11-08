import assert from "node:assert/strict";
import { test } from "node:test";

import { withoutSecrets } from "./error-secrets.ts";

const SIZE = 256 * 1024;
const SMALL = SIZE / 8;
const RUNS = 5;
const TRIES = 4;
/* linear growth is 8x here, quadratic is 64x */
const MAX_GROWTH = 32;
/* clock resolution floor, in ms */
const FLOOR_MS = 0.05;

const LINES: ReadonlyArray<[string, (size: number) => string]> = [
  ["unbroken letters", (size) => "a".repeat(size)],
  ["repeated a=b", (size) => "a=b ".repeat(size / 4)],
  ["dotted words", (size) => "a.".repeat(size / 2)],
  ["only dots", (size) => ".".repeat(size)],
  ["dots between letters", (size) => `a${".".repeat(size)}a`],
  ["mixed case run", (size) => "Ab1".repeat(size / 3)],
  ["repeated jwt head", (size) => "eyJ".repeat(size / 3)],
  ["repeated flags", (size) => "--a ".repeat(size / 4)],
  ["repeated quoted keys", (size) => '"a":"b",'.repeat(size / 8)],
  ["unbroken secret word", (size) => "password".repeat(size / 8)],
  ["repeated secret pairs", (size) => "token=a ".repeat(size / 8)],
  ["repeated escaped pairs", (size) => '\\"password\\":\\"x\\",'.repeat(size / 16)],
  ["repeated unclosed flags", (size) => '--note "x --password '.repeat(size / 20)],
];

/* fastest run: load only adds time */
function bestMs(line: string): number {
  let best = Infinity;

  for (let run = 0; run < RUNS; run += 1) {
    const started = performance.now();

    withoutSecrets(line);
    best = Math.min(best, performance.now() - started);
  }

  return Math.max(best, FLOOR_MS);
}

function growth(make: (size: number) => string): number {
  return bestMs(make(SIZE)) / bestMs(make(SMALL));
}

/* two sizes per run; retry under load */
for (const [name, make] of LINES) {
  test(`masking stays linear: ${name}`, () => {
    let last = Infinity;

    for (let attempt = 0; attempt < TRIES && last >= MAX_GROWTH; attempt += 1) {
      last = growth(make);
    }

    assert.ok(last < MAX_GROWTH, `${name}: 8x the input took ${last.toFixed(1)}x the time`);
  });
}
