import assert from "node:assert/strict";
import { test } from "node:test";

import { barLevel, formatTokens, percentUsed } from "./context-format.ts";

test("token counts read in k and M", () => {
  const table: [number, string][] = [
    [0, "0"],
    [999, "999"],
    [1_000, "1k"],
    [12_340, "12.3k"],
    [98_700, "98.7k"],
    [120_000, "120k"],
    [999_600, "1M"],
    [1_000_000, "1M"],
    [1_500_000, "1.5M"],
  ];

  for (const [count, text] of table) {
    assert.equal(formatTokens(count), text);
  }
});

test("percent used rounds, with the edges named", () => {
  assert.equal(percentUsed(0, 200_000).label, "0% used");
  assert.equal(percentUsed(400, 100_000).label, "<1% used");
  assert.equal(percentUsed(12_000, 200_000).label, "6% used");
  assert.equal(percentUsed(250_000, 200_000).label, "100% used");
  assert.equal(percentUsed(5, 0).label, "100% used");
});

test("the bar turns amber at 80 and red at 95", () => {
  assert.equal(barLevel(79.9), "ok");
  assert.equal(barLevel(80), "high");
  assert.equal(barLevel(94.9), "high");
  assert.equal(barLevel(95), "full");
});
