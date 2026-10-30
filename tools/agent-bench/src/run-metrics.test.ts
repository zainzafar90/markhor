import assert from "node:assert/strict";
import { test } from "node:test";

import { costOf, type PriceTable } from "./prices.ts";
import { runMetrics } from "./run-metrics.ts";
import { addUsage, parseUsage, UNKNOWN_USAGE } from "./usage-shape.ts";
import type { MarkhorEvent } from "./markhor-event.ts";

const PRICES: PriceTable = {
  date: "2026-10-25",
  models: {
    "claude-opus-5-5": {
      uncachedInput: 4,
      cacheRead: 0.2,
      cacheWrite5m: 5,
      cacheWrite1h: 8,
      output: 20,
    },
  },
};

let seq = 0;

function event(
  type: string,
  second: number,
  data: Record<string, unknown>,
  ids: { command: string; run: string | null },
): MarkhorEvent {
  seq += 1;

  return {
    seq,
    conversationId: "c",
    runId: ids.run,
    commandId: ids.command,
    at: new Date(Date.UTC(2026, 9, 25, 0, 0, second)).toISOString(),
    type,
    data,
  };
}

function turn(
  command: string,
  run: string,
  start: number,
  harness: string,
  usage: Record<string, unknown> | null,
) {
  const ids = { command, run };
  const events = [
    event("command.accepted", start, { settings_snapshot: { harness } }, { command, run: null }),
    event("run.started", start + 1, { model: "claude-opus-5-5[1m]" }, ids),
    event("run.text", start + 3, { text: "hi" }, ids),
  ];

  if (usage !== null) {
    events.push(event("run.usage", start + 9, usage, ids));
  }

  events.push(event("run.ended", start + 10, { status: "completed" }, ids));

  return events;
}

test("legacy Claude input excludes cache reads; Codex input includes them", () => {
  const legacy = {
    input_tokens: 100,
    output_tokens: 10,
    cache_read_tokens: 900,
    cache_write_tokens: 50,
  };

  assert.deepEqual(parseUsage(legacy, "claude").usage, {
    uncachedInput: 100,
    cacheRead: 900,
    cacheWrite5m: 50,
    cacheWrite1h: 0,
    output: 10,
  });
  assert.deepEqual(
    parseUsage({ ...legacy, input_tokens: 1000, cache_write_tokens: null }, "codex").usage,
    {
      uncachedInput: 100,
      cacheRead: 900,
      cacheWrite5m: null,
      cacheWrite1h: null,
      output: 10,
    },
  );
  assert.equal(parseUsage(legacy, "opencode").usage.uncachedInput, null);
});

const counts = (n: number) => ({
  uncached_input_tokens: n,
  cache_read_tokens: n + 1,
  cache_write_tokens: n + 5,
  cache_write_5m_tokens: n + 2,
  cache_write_1h_tokens: n + 3,
  output_tokens: n + 4,
  reported_cost_usd: null,
});

test("the explicit record sums only this run's numbers", () => {
  const parsed = parseUsage(
    { scope: "tree", completeness: "complete", run: counts(5), session: counts(500), models: [] },
    "codex",
  );

  assert.equal(parsed.shape, "explicit");
  assert.deepEqual(parsed.usage, {
    uncachedInput: 5,
    cacheRead: 6,
    cacheWrite5m: 7,
    cacheWrite1h: 8,
    output: 9,
  });
});

test("unknown children or an unsplit cache write is a lower bound", () => {
  const run = {
    uncached_input_tokens: 1,
    cache_read_tokens: 2,
    cache_write_tokens: 3,
    cache_write_5m_tokens: null,
    cache_write_1h_tokens: null,
    output_tokens: 4,
    reported_cost_usd: null,
  };
  const unsplit = parseUsage({ scope: "tree", completeness: "complete", run }, "claude");
  const children = parseUsage(
    {
      scope: "self_only",
      completeness: "children_unknown",
      run: { ...run, cache_write_5m_tokens: 3, cache_write_1h_tokens: 0 },
    },
    "codex",
  );

  assert.equal(unsplit.shape, "partial");
  assert.equal(unsplit.usage.cacheWrite5m, 3);
  assert.equal(unsplit.usage.cacheWrite1h, 0);
  assert.equal(children.shape, "partial");
  assert.equal(parseUsage({ completeness: "complete", run: null }, "claude").usage.output, null);
});

test("unknown stays unknown when summed and priced", () => {
  const known = { uncachedInput: 1, cacheRead: 1, cacheWrite5m: 1, cacheWrite1h: 1, output: 1 };

  assert.deepEqual(addUsage(known, UNKNOWN_USAGE), UNKNOWN_USAGE);
  assert.equal(costOf(known, null).usd, null);
  assert.equal(costOf(known, null).lowerBoundUsd, 0);
});

test("metrics sum every run in the tree", () => {
  const usage = {
    input_tokens: 1_000_000,
    output_tokens: 100_000,
    cache_read_tokens: 0,
    cache_write_tokens: 0,
  };
  const metrics = runMetrics(
    [turn("a", "r1", 0, "claude", usage), turn("b", "r2", 20, "claude", usage)],
    PRICES,
  );

  assert.equal(metrics.turns, 2);
  assert.equal(metrics.activeMs, 20_000);
  assert.equal(metrics.spanMs, 30_000);
  assert.equal(metrics.firstTextMs, 3_000);
  assert.equal(metrics.usage.uncachedInput, 2_000_000);
  assert.equal(metrics.legacyUsageRuns, 2);
  assert.equal(metrics.unknownUsageRuns, 0);
  assert.ok(
    metrics.costUsd !== null && Math.abs(metrics.costUsd - 12) < 1e-9,
    String(metrics.costUsd),
  );
  assert.deepEqual(metrics.models, ["claude-opus-5-5[1m]"]);
});

test("a run without usage makes the cost unknown but keeps the lower bound", () => {
  const usage = {
    input_tokens: 1_000_000,
    output_tokens: 0,
    cache_read_tokens: 0,
    cache_write_tokens: 0,
  };
  const metrics = runMetrics(
    [turn("a", "r1", 0, "claude", usage), turn("b", "r2", 20, "claude", null)],
    PRICES,
  );

  assert.equal(metrics.unknownUsageRuns, 1);
  assert.equal(metrics.costUsd, null);
  assert.equal(metrics.usage.output, null);
  assert.ok(Math.abs(metrics.costLowerBoundUsd - 4) < 1e-9);
});
