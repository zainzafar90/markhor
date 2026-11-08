import assert from "node:assert/strict";
import { test } from "node:test";

import type { TokenCounts } from "../contract/agent/usage-contract.ts";
import {
  chatUsageCell,
  completeness,
  costCell,
  lowerBoundNote,
  RUN_SUM_NOTE,
  tokenCell,
} from "./usage-summary-model.ts";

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
  const line = { runs: 3, unknown_runs: 0, partial_runs: 0, counts: COUNTS };

  assert.deepEqual(tokenCell(line, "uncached_input_tokens"), {
    text: "41.2K",
    exact: "41,234 tokens",
  });
  assert.equal(tokenCell(line, "output_tokens").text, "1.86M");
  assert.equal(costCell(line).text, "$4.82");
  assert.equal(completeness(line), "exact");
});

test("runs without usage turn every sum into a labelled lower bound", () => {
  const line = { runs: 3, unknown_runs: 1, partial_runs: 0, counts: COUNTS };

  assert.equal(tokenCell(line, "uncached_input_tokens").text, "≥41.2K");
  assert.equal(tokenCell(line, "uncached_input_tokens").exact, "At least 41,234 tokens");
  assert.equal(costCell(line).text, "≥$4.82");
  assert.equal(lowerBoundNote(line), "1 of 3 runs reported no usage; totals count the other 2.");
});

test("unknown fields and unknown sums show a dash, never zero", () => {
  const known = { runs: 1, unknown_runs: 0, partial_runs: 0, counts: COUNTS };
  const none = { runs: 2, unknown_runs: 2, partial_runs: 0, counts: null };

  assert.equal(tokenCell(known, "cache_read_tokens").text, "—");
  assert.equal(tokenCell(none, "output_tokens").exact, "No run reported usage");
  assert.equal(costCell(none).text, "—");
  assert.equal(
    costCell({
      runs: 1,
      unknown_runs: 0,
      partial_runs: 0,
      counts: { ...COUNTS, reported_cost_usd: null },
    }).exact,
    "The agent didn't report a cost",
  );
});

test("runs missing sub-agent tokens make exact-looking sums lower bounds", () => {
  const line = { runs: 3, unknown_runs: 0, partial_runs: 2, counts: COUNTS };

  assert.equal(completeness(line), "lower-bound");
  assert.equal(tokenCell(line, "output_tokens").text, "≥1.86M");
  assert.equal(lowerBoundNote(line), "2 of 3 runs left out sub-agent tokens.");
  assert.equal(
    lowerBoundNote({ ...line, unknown_runs: 1 }),
    "1 of 3 runs reported no usage; totals count the other 2. 2 of 3 runs left out sub-agent tokens.",
  );
});

test("an older server's missing partial_runs is unknown completeness, not exact", () => {
  const older = { runs: 1, unknown_runs: 0, partial_runs: null, counts: COUNTS };

  assert.equal(completeness(older), "maybe-partial");
  assert.equal(tokenCell(older, "output_tokens").text, "≥1.86M");
  assert.equal(
    tokenCell(older, "output_tokens").exact,
    "1,860,000 tokens; may exclude sub-agent tokens",
  );
  assert.match(costCell(older).exact, /may exclude sub-agent tokens/);
  assert.match(chatUsageCell(older).exact, /may exclude sub-agent tokens/);
  assert.equal(
    lowerBoundNote(older),
    "This server doesn't say if runs left out sub-agent tokens; totals may exclude them.",
  );
});

test("a chat's line is short enough for one panel line and marks partial totals", () => {
  const line = { runs: 1, unknown_runs: 0, partial_runs: 1, counts: COUNTS };

  assert.equal(chatUsageCell(line).text, "≥41.2K in · ≥1.86M out · 1 run");
  assert.match(chatUsageCell(line).exact, /left out sub-agent tokens/);
  assert.equal(chatUsageCell({ ...line, runs: 0, counts: null }).text, "No runs yet");
  assert.equal(
    chatUsageCell({ runs: 2, unknown_runs: 2, partial_runs: 0, counts: null }).text,
    "2 runs · usage unknown",
  );
});

test("the totals note says unfinished Claude sub-agents are not counted", () => {
  assert.match(RUN_SUM_NOTE, /sub-agents still running/);
});
