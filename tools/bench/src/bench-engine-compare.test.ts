import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { classifyGate } from "./bench-engine-classes.ts";
import { compareEngines } from "./bench-engine-compare.ts";
import { firstNumber, judge } from "./bench-engine-verdict.ts";
import type { Gate } from "./bench-gates.ts";

function gate(scenario: string, name: string, target: string, measured: string, pass = true): Gate {
  return { scenario, name, target, measured, pass };
}

const S7 = (measured: string): Gate => gate("S7", "Warm switch p95", "≤ 16 ms", measured);
const S8 = (pass: boolean): Gate =>
  gate("S8", "Frames off the bottom", "0", pass ? "0 of 90" : "3 of 90", pass);

const size = (kib: string): Gate => gate("S1", "First page size", "≤ 256 KiB", `${kib} KiB`);

function one(chrome: Gate, webkit: Gate) {
  const [row] = compareEngines({ gates: [chrome], own: [] }, { gates: [webkit], own: [] });

  assert.ok(row);

  return row;
}

describe("classifyGate", () => {
  it("labels every kind of measurement", () => {
    const heap = classifyGate(gate("S3", "Client A heap", "≤ 250 MiB", "9 MiB"));
    const longTasks = classifyGate(gate("S2", "Long tasks > 50 ms", "none", "none"));
    const page = classifyGate(gate("S1", "First page size", "≤ 256 KiB", "197.3 KiB"));
    const fps = classifyGate(gate("S2", "Scroll FPS, average", "≥ 55", "60.1"));

    assert.deepEqual([heap.class, heap.allowlisted], ["chrome-only", "JS heap"]);
    assert.equal(longTasks.class, "engine-specific");
    assert.equal(page.check, "equal");
    assert.deepEqual([fps.class, fps.check], ["shared", "absolute"]);
    assert.equal(classifyGate(S7("8 ms")).check, "ratio");
    assert.equal(classifyGate(S8(true)).check, "absolute");
  });

  it("labels the import and to-do gates", () => {
    const list = classifyGate(gate("S15", "First page, Claude", "≤ 150 ms, every run", "40 ms"));
    const todo = classifyGate(
      gate("S16", "Snapshot applied (p95 of the 50 heaviest tasks)", "≤ 16 ms", "4 ms"),
    );

    assert.deepEqual([list.class, list.check], ["shared", "absolute"]);
    assert.deepEqual([todo.class, todo.check], ["engine-specific", "absolute"]);
  });

  it("shows a ratio only where the gate checks one", () => {
    assert.equal(one(S8(true), S8(true)).ratio, null);
  });
});

describe("compareEngines", () => {
  it("passes a WebKit timing within 1.5x of Chrome", () => {
    const row = one(S7("8.0 ms (20 switches)"), S7("10.0 ms (20 switches)"));

    assert.equal(row.verdict, "pass");
    assert.equal(row.ratio, 1.25);
  });

  it("warns above 1.5x and fails above 2.5x though the absolute target holds", () => {
    assert.equal(one(S7("5.0 ms"), S7("9.0 ms")).verdict, "warn");

    const slow = one(S7("5.0 ms"), S7("15.0 ms"));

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
    const heap = gate("S3", "Client A heap", "≤ 250 MiB", "9.5 MiB");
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
    assert.equal(one(size("197.3"), size("197.3")).verdict, "pass");
    assert.equal(one(size("197.3"), size("150.0")).verdict, "fail");
  });

  it("judges on Chrome alone when WebKit was not run", () => {
    const [row] = compareEngines({ gates: [S7("8 ms")], own: [] }, null);

    assert.equal(row?.verdict, "pass");
    assert.equal(row?.why, "");
  });

  it("adds WebKit-only rows and refuses gates that do not pair", () => {
    const footprint = gate("S3", "Client A footprint", "≤ 700 MiB", "420 MiB");
    const rows = compareEngines({ gates: [], own: [] }, { gates: [], own: [footprint] });

    assert.equal(rows[0]?.chrome.kind, "n/a");
    assert.throws(() => one(S7("8 ms"), S8(true)), /S7 on Chrome but S8 on WebKit/);
  });
});

describe("firstNumber", () => {
  it("reads the number a gate measured, else NaN", () => {
    assert.equal(firstNumber("17.8 ms (20 samples)"), 17.8);
    assert.equal(firstNumber("+0.86 MiB"), 0.86);
    assert.equal(firstNumber("worst 9.0 ms of 2"), 9);
    assert.ok(Number.isNaN(firstNumber("none")));
  });
});
