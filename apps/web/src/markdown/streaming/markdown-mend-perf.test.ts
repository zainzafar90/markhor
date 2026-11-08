import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";
import { test } from "node:test";

import { fromMarkdown } from "mdast-util-from-markdown";
import { gfmFromMarkdown } from "mdast-util-gfm";
import { gfm } from "micromark-extension-gfm";

import { closeInline } from "./markdown-mend-inline.ts";
import { mendSource } from "./markdown-mend.ts";

const MARKS = 8_000;
const SMALL_MARKS = MARKS / 8;
/* linear growth is 8x here, quadratic is 64x */
const MAX_GROWTH = 32;
/* clock resolution floor, in ms */
const FLOOR_MS = 0.05;
const TRIES = 4;

const hostile = (marks: number) => `${"**a ".repeat(marks)}${"x_ ".repeat(marks)}[b *c`;

/* load only adds time; minimum is true cost */
function fastest(run: () => void): number {
  const times = Array.from({ length: 5 }, () => {
    const start = performance.now();

    run();

    return performance.now() - start;
  });

  return Math.max(Math.min(...times), FLOOR_MS);
}

function growth(run: (marks: number) => void): number {
  return fastest(() => run(MARKS)) / fastest(() => run(SMALL_MARKS));
}

/* load can skew one pair */
function assertLinear(run: (marks: number) => void): void {
  let last = Infinity;

  for (let attempt = 0; attempt < TRIES && last >= MAX_GROWTH; attempt += 1) {
    last = growth(run);
  }

  assert.ok(last < MAX_GROWTH, `8x the marks took ${last.toFixed(1)}x the time`);
}

const sourceOf = (marks: number) => `- item\n  ~~~\n  ${hostile(marks)}`;
const parse = (source: string) =>
  fromMarkdown(source, { extensions: [gfm()], mdastExtensions: [gfmFromMarkdown()] });

test("56 KB of unmatched marks in a tilde-fenced list mends linearly", () => {
  assert.ok(sourceOf(MARKS).length >= 56_000);

  assertLinear((marks) => {
    const source = sourceOf(marks);

    mendSource(parse(source), source);
  });
});

test("closing 56 KB of unmatched marks in a paragraph stays linear", () => {
  assert.notEqual(closeInline(hostile(MARKS)), null);

  assertLinear((marks) => closeInline(hostile(marks)));
});

test("links packed into one word stay linear", () => {
  assertLinear((marks) => closeInline(`${"[a](b".repeat(marks)} end`));
});

test("unclosed link titles share the rescan budget", () => {
  assertLinear((marks) => closeInline(`${'[a](b "c '.repeat(marks)} end`));
});
