import assert from "node:assert/strict";
import { test } from "node:test";

import { compactionText, contextMeter, formatTokens, meterText } from "./context-meter-model.ts";

function levelAt(used: number): string {
  const meter = contextMeter({ used_tokens: used, window_tokens: 1_000 });

  return meter.kind === "filled" ? meter.level : "none";
}

function divider(before: number | null, after: number | null): string {
  return compactionText({ before_tokens: before, after_tokens: after });
}

test("no reading is unknown, never zero percent", () => {
  const meter = contextMeter(null);

  assert.deepEqual(meter, { kind: "unknown" });
  assert.equal(meterText(meter), "Unknown");
});

test("a known window gives a rounded percent and both counts", () => {
  const meter = contextMeter({ used_tokens: 124_000, window_tokens: 200_000 });

  assert.equal(meterText(meter), "62% · 124K / 200K");
  assert.equal(meter.kind === "filled" && meter.level, "ok");
});

test("an unknown window shows the count alone", () => {
  assert.equal(meterText(contextMeter({ used_tokens: 31_000, window_tokens: null })), "31K used");
});

test("levels warn at three quarters and at nine tenths", () => {
  assert.deepEqual(
    [levelAt(740), levelAt(750), levelAt(894), levelAt(900)],
    ["ok", "high", "high", "full"],
  );
});

test("an overfull context caps at one hundred percent", () => {
  const meter = contextMeter({ used_tokens: 260_000, window_tokens: 258_400 });

  assert.equal(meter.kind === "filled" && meter.percent, 100);
});

test("token counts read like the agents print them", () => {
  assert.deepEqual([950, 1_234, 9_960, 124_400, 1_000_000, 1_250_000].map(formatTokens), [
    "950",
    "1.2K",
    "10K",
    "124K",
    "1M",
    "1.3M",
  ]);
});

test("the divider names whichever counts the agent gave", () => {
  assert.equal(divider(182_000, 31_000), "Context compacted · 182K → 31K");
  assert.equal(divider(182_000, null), "Context compacted · was 182K");
  assert.equal(divider(null, 31_000), "Context compacted · now 31K");
  assert.equal(divider(null, null), "Context compacted");
});
