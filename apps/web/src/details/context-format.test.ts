import assert from "node:assert/strict";
import { test } from "node:test";

import { barLevel, formatTokens, percentUsed, usageRows } from "./context-format.ts";

test("only reported, non-zero counts become rows", () => {
  const counts = {
    uncached_input_tokens: 1_200,
    cache_read_tokens: 41_000,
    cache_write_tokens: null,
    cache_write_5m_tokens: null,
    cache_write_1h_tokens: null,
    output_tokens: 3_000,
    reported_cost_usd: null,
  };

  assert.deepEqual(usageRows(counts), [
    { label: "Input", value: "1.2k" },
    { label: "Cached", value: "41k" },
    { label: "Output", value: "3k" },
  ]);
  assert.deepEqual(
    usageRows({ ...counts, cache_write_tokens: 500 }).map((row) => row.label),
    ["Input", "Cached", "Cache writes", "Output"],
  );
  assert.deepEqual(usageRows(null), []);
  assert.deepEqual(
    usageRows({ ...counts, uncached_input_tokens: 0, cache_read_tokens: 0, output_tokens: 0 }),
    [],
  );
});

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
