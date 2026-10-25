import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";
import { test } from "node:test";

import { fromMarkdown } from "mdast-util-from-markdown";
import { gfmFromMarkdown } from "mdast-util-gfm";
import { gfm } from "micromark-extension-gfm";

import { closeInline } from "./markdown-mend-inline.ts";
import { mendSource } from "./markdown-mend.ts";

/* ~3 ms here; generous to avoid flakes */
const MEND_BUDGET_MS = 25;

const MARKS = 8_000;

const HOSTILE = `${"**a ".repeat(MARKS)}${"x_ ".repeat(MARKS)}[b *c`;

function slowest(run: () => void): number {
  const times = Array.from({ length: 3 }, () => {
    const start = performance.now();

    run();

    return performance.now() - start;
  });

  return Math.max(...times);
}

test("56 KB of unmatched marks in a tilde-fenced list mends fast", () => {
  const source = `- item\n  ~~~\n  ${HOSTILE}`;
  const root = fromMarkdown(source, { extensions: [gfm()], mdastExtensions: [gfmFromMarkdown()] });

  assert.ok(source.length >= 56_000);

  const ms = slowest(() => mendSource(root, source));

  assert.ok(ms < MEND_BUDGET_MS, `mend took ${ms.toFixed(1)} ms`);
});

test("closing 56 KB of unmatched marks in a paragraph stays linear", () => {
  assert.notEqual(closeInline(HOSTILE), null);

  const ms = slowest(() => closeInline(HOSTILE));

  assert.ok(ms < MEND_BUDGET_MS, `mend took ${ms.toFixed(1)} ms`);
});

test("links packed into one word stay linear", () => {
  const packed = `${"[a](b".repeat(MARKS)} end`;
  const ms = slowest(() => closeInline(packed));

  assert.ok(ms < MEND_BUDGET_MS, `mend took ${ms.toFixed(1)} ms`);
});

test("unclosed link titles share the rescan budget", () => {
  const titles = `${'[a](b "c '.repeat(MARKS)} end`;
  const ms = slowest(() => closeInline(titles));

  assert.ok(ms < MEND_BUDGET_MS, `mend took ${ms.toFixed(1)} ms`);
});
