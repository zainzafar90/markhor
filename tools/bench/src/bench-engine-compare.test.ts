import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { classifyGate } from "./bench-engine-classes.ts";
import { compareEngines } from "./bench-engine-compare.ts";
import { judge } from "./bench-engine-verdict.ts";
import { timing, type Gate, type GateKind } from "./bench-gate-builders.ts";

function gate(scenario: string, name: string, kind: GateKind, value: number, pass = true): Gate {
  return { scenario, name, target: "t", measured: String(value), value, kind, pass };
}

const S7 = (value: number): Gate => timing("S7", "Warm switch p95", value, 16, "(20 switches)");
const S8 = (pass: boolean): Gate =>
  gate("S8", "Frames off the bottom", "plain", pass ? 0 : 3, pass);

const size = (kib: number): Gate => gate("S1", "First page size", "server-equal", kib);

function one(chrome: Gate, webkit: Gate) {
  const [row] = compareEngines({ gates: [chrome], own: [] }, { gates: [webkit], own: [] });

  assert.ok(row);

  return row;
}

describe("classifyGate", () => {
  it("labels every kind of measurement", () => {
    const heap = classifyGate(gate("S3", "Client A heap", "heap", 9));
    const longTasks = classifyGate(gate("S2", "Long tasks > 50 ms", "long-tasks", 0));
    const page = classifyGate(size(197.3));
    const fps = classifyGate(gate("S2", "Scroll FPS, average", "plain", 60.1));

    assert.deepEqual([heap.class, heap.allowlisted], ["chrome-only", "JS heap"]);
    assert.equal(longTasks.class, "engine-specific");
    assert.equal(page.check, "equal");
    assert.deepEqual([fps.class, fps.check], ["shared", "absolute"]);
    assert.equal(classifyGate(S7(8)).check, "ratio");
    assert.equal(classifyGate(S8(true)).check, "absolute");
  });

  it("labels the import and to-do gates", () => {
    const list = classifyGate(gate("S15", "First page, Claude", "server-once", 40));
    const todo = classifyGate(gate("S16", "Snapshot applied", "trace-gaps", 4));

    assert.deepEqual([list.class, list.check], ["shared", "absolute"]);
    assert.deepEqual([todo.class, todo.check], ["engine-specific", "absolute"]);
  });

  it("shows a ratio only where the gate checks one", () => {
    assert.equal(one(S8(true), S8(true)).ratio, null);
  });
});

describe("compareEngines", () => {
  it("passes a WebKit timing within 1.5x of Chrome", () => {
    const row = one(S7(8), S7(10));

    assert.equal(row.verdict, "pass");
    assert.equal(row.ratio, 1.25);
  });

  it("warns above 1.5x and fails above 2.5x though the absolute target holds", () => {
    assert.equal(one(S7(5), S7(9)).verdict, "warn");

    const slow = one(S7(5), S7(15));

    assert.equal(slow.verdict, "fail");
    assert.match(slow.why, /ratio above 2.5/);
  });

  it("fails a broken functional gate on WebKit only", () => {
    const row = one(S8(true), S8(false));

    assert.equal(row.verdict, "fail");
    assert.equal(row.ratio, null);
  });

  it("fails as not measured when the WebKit run produced nothing", () => {
    const [row] = compareEngines({ gates: [S8(true)], own: [] }, { error: "proxy meter missing" });

    assert.equal(row?.verdict, "fail");
    assert.equal(row?.webkit.kind, "not measured");
    assert.match(row?.why ?? "", /proxy meter missing/);
  });

  it("marks chrome-only rows n/a and fails them unless allowlisted", () => {
    const heap = gate("S3", "Client A heap", "heap", 9.5);
    const row = one(heap, heap);

    assert.equal(row.webkit.kind, "n/a");
    assert.equal(row.verdict, "pass");

    const unlisted = judge(
      { ...row, classification: { ...row.classification, allowlisted: null } },
      { chrome: true, webkit: true },
    );

    assert.equal(unlisted.verdict, "fail");
  });

  it("fails a server number that differs between engines", () => {
    assert.equal(one(size(197.3), size(197.3)).verdict, "pass");
    assert.equal(one(size(197.3), size(150)).verdict, "fail");
  });

  it("judges on Chrome alone when WebKit was not run", () => {
    const [row] = compareEngines({ gates: [S7(8)], own: [] }, null);

    assert.equal(row?.verdict, "pass");
    assert.equal(row?.why, "");
  });

  it("adds WebKit-only rows and refuses gates that do not pair", () => {
    const footprint = gate("S3", "Client A footprint", "footprint", 420);
    const rows = compareEngines({ gates: [], own: [] }, { gates: [], own: [footprint] });

    assert.equal(rows[0]?.chrome.kind, "n/a");
    assert.equal(
      rows[0]?.classification.method,
      "WebContent process footprint, stands in for JS heap",
    );
    assert.throws(() => one(S7(8), S8(true)), /S7 on Chrome but S8 on WebKit/);
  });
});

describe("ratioOf", () => {
  it("divides the gated values, not the display text", () => {
    assert.equal(one(S7(0.4), S7(0.6)).ratio?.toFixed(2), "1.50");
    assert.equal(one(S7(0), S7(0)).ratio, 1);
  });

  it("warns within 5% over the limit, fails beyond it", () => {
    assert.equal(one(S7(8), S7(16.8)).verdict, "warn");
    assert.equal(one(S7(16.5), S7(10)).verdict, "warn");
    assert.equal(one(S7(8), S7(16.9)).verdict, "fail");
  });

  it("gives no grace to gates without a limit", () => {
    assert.equal(one(S8(true), S8(false)).verdict, "fail");
  });
});
