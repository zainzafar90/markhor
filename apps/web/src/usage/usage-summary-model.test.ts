import assert from "node:assert/strict";
import { test } from "node:test";

import type { TokenCounts } from "../contract/usage-contract.ts";
import { costCell, isLowerBound, lowerBoundNote, tokenCell } from "./usage-summary-model.ts";

const COUNTS: TokenCounts = {
  uncached_input_tokens: 41_234,
  cache_read_tokens: null,
  cache_write_tokens: 2_000,
  cache_write_5m_tokens: 0,
  cache_write_1h_tokens: 2_000,
  output_tokens: 1_860_000,
  reported_cost_usd: 4.8211,
};

test("complete sums show as exact compact numbers", () => {
  const line = { runs: 3, unknown_runs: 0, counts: COUNTS };

  assert.deepEqual(tokenCell(line, "uncached_input_tokens"), {
    text: "41.2K",
    exact: "41,234 tokens",
  });
  assert.equal(tokenCell(line, "output_tokens").text, "1.86M");
  assert.equal(costCell(line).text, "$4.82");
  assert.equal(isLowerBound(line), false);
});

test("runs without usage turn every sum into a labelled lower bound", () => {
  const line = { runs: 3, unknown_runs: 1, counts: COUNTS };

  assert.equal(tokenCell(line, "uncached_input_tokens").text, "≥41.2K");
  assert.equal(tokenCell(line, "uncached_input_tokens").exact, "At least 41,234 tokens");
  assert.equal(costCell(line).text, "≥$4.82");
  assert.equal(lowerBoundNote(line), "1 of 3 runs reported no usage; totals count the other 2.");
});

test("unknown fields and unknown sums show a dash, never zero", () => {
  const known = { runs: 1, unknown_runs: 0, counts: COUNTS };
  const none = { runs: 2, unknown_runs: 2, counts: null };

  assert.equal(tokenCell(known, "cache_read_tokens").text, "—");
  assert.equal(tokenCell(none, "output_tokens").exact, "No run reported usage");
  assert.equal(costCell(none).text, "—");
  assert.equal(
    costCell({ runs: 1, unknown_runs: 0, counts: { ...COUNTS, reported_cost_usd: null } }).exact,
    "The agent didn't report a cost",
  );
});
