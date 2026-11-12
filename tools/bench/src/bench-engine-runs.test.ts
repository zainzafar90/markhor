import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { createByteLog, requestPath } from "./bench-byte-meter.ts";
import type { Run } from "./bench-composer.ts";
import { newPid } from "./bench-engine-memory.ts";
import { compareGroups, pairNotes, sideOf } from "./bench-engine-runs.ts";
import type { Engine, Outcome, PerEngine } from "./bench-engine.ts";
import { timing } from "./bench-gate-builders.ts";
import { gapTasks } from "./bench-trace.ts";

const RUN: Run = {
  gates: [timing("S7", "Warm switch", 8, 16)],
  own: [],
  notes: [{ scenario: "S3", name: "JS heap A", value: "9 MiB" }],
  results: { open: 1 },
};

describe("sideOf and compareGroups", () => {
  const both: Engine[] = ["chromium", "webkit"];
  const ok: Outcome<Run> = { ok: true, value: RUN };
  const failed: Outcome<Run> = { ok: false, error: "transcript kept scrolling" };

  it("keeps not run, failed and measured apart", () => {
    assert.equal(sideOf("webkit", ["chromium"], ok).gates, null);
    assert.deepEqual(sideOf("webkit", both, failed).gates, { error: "transcript kept scrolling" });
    assert.deepEqual(sideOf("webkit", both, undefined).gates, { error: "not run" });
    assert.deepEqual(sideOf("chromium", both, ok).gates, { gates: RUN.gates, own: [] });
  });

  it("costs a failed group only its own rows", () => {
    const broken: PerEngine<Run> = new Map<Engine, Outcome<Run>>([
      ["chromium", ok],
      ["webkit", failed],
    ]);
    const fine: PerEngine<Run> = new Map<Engine, Outcome<Run>>([
      ["chromium", ok],
      ["webkit", ok],
    ]);
    const compared = compareGroups(both, [broken, fine]);

    assert.deepEqual(
      compared.rows.map((row) => row.verdict),
      ["fail", "pass"],
    );
    assert.deepEqual(compared.failures, ["WebKit: transcript kept scrolling"]);
    assert.equal(compared.results.webkit.length, 1);
  });
});

describe("pairNotes", () => {
  it("says a WebKit heap note is really a footprint", () => {
    const [row] = pairNotes(RUN.notes, [{ scenario: "S3", name: "JS heap A", value: "300 MiB" }]);

    assert.deepEqual(row, {
      scenario: "S3",
      name: "JS heap A",
      chrome: "9 MiB",
      webkit: "300 MiB (WebContent footprint in Playwright WebKit: harness-inflated, not a gate)",
    });
  });
});

describe("engine measurements", () => {
  it("names the request a proxied response belongs to", () => {
    assert.equal(
      requestPath(Buffer.from("GET /v1/events?after=3 HTTP/1.1\r\nHost: x\r\n")),
      "/v1/events?after=3",
    );
    assert.equal(requestPath(Buffer.from('{"text":"GET / HTTP/1.1"}')), null);

    const log = createByteLog();

    log.note(100, "http://h/v1/find?q=a");
    log.note(50, "http://h/v1/events");

    assert.equal(log.bytesBetween(0, Date.now()), 150);
    assert.equal(log.bytesFor("/find?", 0, Date.now()), 100);
  });

  it("needs exactly one new WebContent process per page", () => {
    assert.equal(newPid(new Set([1]), new Set([1, 7])), 7);
    assert.throws(() => newPid(new Set([1]), new Set([1])), /found 0/);
    assert.throws(() => newPid(new Set(), new Set([2, 3])), /found 2/);
  });

  it("turns rAF gaps into main-thread time beyond one frame", () => {
    const tasks = gapTasks([16, 17, 50]);

    assert.equal(tasks.count, 3);
    assert.equal(tasks.overFrame, 1);
    assert.ok(Math.abs(tasks.worstMs - (50 - 1000 / 60)) < 1e-9);
    assert.ok(Number.isNaN(gapTasks([]).worstMs));
  });
});
