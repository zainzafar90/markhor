import assert from "node:assert/strict";
import { describe, it } from "node:test";

import {
  activityGates,
  maxPerSecond,
  toolResultPaintMs,
  type ActivityResults,
  type LabelWrite,
  type PassResult,
} from "./bench-gates-activity.ts";

function write(text: string, at: number, paintAt: number | null = at + 8): LabelWrite {
  return { text, at, paintAt };
}

function pass(overrides: Partial<PassResult> = {}): PassResult {
  return {
    windowMs: 10_000,
    labels: [write("Running `pnpm test`", 0), write("Working", 1_000)],
    renders: { "activity-line": 0, "activity-panel": 0 },
    longTasks: [],
    toolEvents: [{ type: "run.tool_result", at: 995 }],
    ...overrides,
  };
}

function results(overrides: Partial<ActivityResults> = {}): ActivityResults {
  return {
    collapsed: pass(),
    expanded: pass(),
    lineNodes: 5,
    derive: { p95Ms: 0.01, updates: 1_000 },
    reload: { shownSeconds: 12, ageSeconds: 12.4 },
    ...overrides,
  };
}

const failing = (gates: ReturnType<typeof activityGates>) =>
  gates.filter((gate) => !gate.pass).map((gate) => gate.name);

describe("maxPerSecond", () => {
  it("counts the busiest second, not the average", () => {
    assert.equal(maxPerSecond([0, 100, 200, 300, 5_000]), 4);
    assert.equal(maxPerSecond([0, 250, 500, 750, 1_000]), 4);
    assert.equal(maxPerSecond([]), 0);
  });
});

describe("toolResultPaintMs", () => {
  it("measures from the result event to the paint of the next different label", () => {
    const labels = [write("Running `ls`", 0), write("Working", 1_004, 1_020)];

    assert.deepEqual(toolResultPaintMs([{ type: "run.tool_result", at: 1_000 }], labels), [20]);
  });

  it("counts a label written just before the event stamp, as the stream is read twice", () => {
    const labels = [write("Running `ls`", 0), write("Working", 996, 1_012)];

    assert.deepEqual(toolResultPaintMs([{ type: "run.tool_result", at: 1_000 }], labels), [12]);
  });

  it("skips results whose label never changed rather than counting them as fast", () => {
    const labels = [write("Running `ls`", 0)];

    assert.deepEqual(toolResultPaintMs([{ type: "run.tool_result", at: 1_000 }], labels), []);
  });
});

describe("activityGates", () => {
  it("passes a calm run", () => {
    assert.deepEqual(failing(activityGates(results())), []);
  });

  it("fails when the tail renders more than four times a second", () => {
    const busy = pass({ renders: { "activity-line": 100, "activity-panel": 0 } });

    assert.match(failing(activityGates(results({ collapsed: busy })))[0] ?? "", /Tail renders/);
  });

  it("fails when the label changes five times in one second", () => {
    const labels = [0, 200, 400, 600, 800].map((at) => write(`thought ${at}`, at));

    assert.match(
      failing(activityGates(results({ expanded: pass({ labels }) })))[0] ?? "",
      /Label changes/,
    );
  });

  it("fails when a long task lands while expanded and streaming", () => {
    const slow = pass({ longTasks: [{ start: 5, duration: 80 }] });

    assert.match(failing(activityGates(results({ expanded: slow })))[0] ?? "", /Long tasks/);
  });

  it("fails a collapsed line with more than six elements", () => {
    assert.match(failing(activityGates(results({ lineNodes: 9 })))[0] ?? "", /DOM/);
  });

  it("fails when the label never moved, so a dead line cannot pass", () => {
    const dead = pass({ labels: [] });

    assert.ok(failing(activityGates(results({ collapsed: dead }))).length > 0);
  });

  it("fails an elapsed that is off by more than two seconds after reload", () => {
    const wrong = results({ reload: { shownSeconds: 0, ageSeconds: 12 } });

    assert.match(failing(activityGates(wrong))[0] ?? "", /reload/);
  });

  it("fails a slow derivation", () => {
    const slow = results({ derive: { p95Ms: 0.5, updates: 1_000 } });

    assert.match(failing(activityGates(slow))[0] ?? "", /derivation/);
  });
});
