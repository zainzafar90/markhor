import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { MIB } from "./bench-gate-builders.ts";
import { chunkSizes, isChunkOf } from "./bench-gate-counts.ts";
import {
  MAIN_GZIP_BASELINE,
  terminalGates,
  type TerminalMeasured,
} from "./bench-gates-terminal.ts";

function measured(overrides: Partial<TerminalMeasured> = {}): TerminalMeasured {
  return {
    echoMs: Array.from({ length: 100 }, () => 2),
    reattach: { firstSnapshotMs: 40, snapshotBytes: MIB },
    flood: {
      bytes: 20_000_000,
      seconds: 4,
      cpuMs: 2_000,
      rssBeforeKib: 9_000,
      rssPeakKib: 12_000,
      maxGapMs: 30,
      shellAnswersAfter: true,
    },
    idle: { seconds: 5, cpuMs: 0, events: 0 },
    chunks: {
      gzipBytes: 90_000,
      mainGzipBytes: MAIN_GZIP_BASELINE,
      files: ["assets/terminal-pane-a.js"],
    },
    ...overrides,
  };
}

const failing = (overrides: Partial<TerminalMeasured>): string[] =>
  terminalGates(measured(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("S41 and S18 terminal gates", () => {
  it("a run inside every budget passes every gate", () => {
    assert.deepEqual(failing({}), []);
  });

  it("slow echoes fail on the 95th percentile, not on the mean", () => {
    const echoMs = [
      ...Array.from({ length: 90 }, () => 2),
      ...Array.from({ length: 10 }, () => 40),
    ];

    assert.equal(failing({ echoMs }).length, 1);
  });

  it("no echo samples fail instead of passing on nothing", () => {
    assert.equal(failing({ echoMs: [] }).length, 1);
  });

  it("a slow reattach fails, and so does a snapshot smaller than the kept megabyte", () => {
    assert.equal(failing({ reattach: { firstSnapshotMs: 301, snapshotBytes: MIB } }).length, 1);
    assert.equal(failing({ reattach: { firstSnapshotMs: 40, snapshotBytes: MIB - 1 } }).length, 1);
  });

  it("a flood that keeps more than one core busy fails", () => {
    const flood = { ...measured().flood, cpuMs: 4_500 };

    assert.equal(failing({ flood }).length, 1);
  });

  it("more than 8 MiB of resident growth fails", () => {
    const flood = { ...measured().flood, rssPeakKib: 9_000 + 8 * 1024 + 1 };

    assert.equal(failing({ flood }).length, 1);
  });

  it("a shell that stops answering after the flood fails", () => {
    const flood = { ...measured().flood, shellAnswersAfter: false };

    assert.equal(failing({ flood }).length, 1);
  });

  it("an idle terminal that uses 26 ms of cpu or sends one event fails", () => {
    assert.equal(failing({ idle: { seconds: 5, cpuMs: 26, events: 0 } }).length, 1);
    assert.equal(failing({ idle: { seconds: 5, cpuMs: 0, events: 1 } }).length, 1);
  });

  it("terminal chunks over 300 KiB gzip fail", () => {
    const chunks = { ...measured().chunks, gzipBytes: 300 * 1024 + 1 };

    assert.equal(failing({ chunks }).length, 1);
  });

  it("a main bundle that grew by more than half a KiB fails, half a KiB passes", () => {
    const grown = { ...measured().chunks, mainGzipBytes: MAIN_GZIP_BASELINE + 513 };
    const allowed = { ...measured().chunks, mainGzipBytes: MAIN_GZIP_BASELINE + 512 };

    assert.equal(failing({ chunks: grown }).length, 1);
    assert.deepEqual(failing({ chunks: allowed }), []);
  });
});

describe("terminal chunk files", () => {
  it("only terminal-prefixed js and css assets count", () => {
    assert.equal(isChunkOf("terminal", "terminal-pane-CSE74t1X.js"), true);
    assert.equal(isChunkOf("terminal", "terminal-xterm-BrP-ENHg.css"), true);
    assert.equal(isChunkOf("terminal", "index-B1HlkLog.js"), false);
    assert.equal(isChunkOf("terminal", "terminal-pane.js.map"), false);
  });

  it("sizes add every terminal chunk and name the files", () => {
    const sizes = chunkSizes(
      "terminal",
      [
        { file: "terminal-api-a.js", gzipBytes: 1_000 },
        { file: "terminal-xterm-b.js", gzipBytes: 80_000 },
      ],
      224_000,
    );

    assert.equal(sizes.gzipBytes, 81_000);
    assert.equal(sizes.mainGzipBytes, 224_000);
    assert.deepEqual(sizes.files, ["terminal-api-a.js", "terminal-xterm-b.js"]);
  });

  it("a build with no terminal chunk is an error, so the size gate cannot pass on nothing", () => {
    assert.throws(() => chunkSizes("terminal", [], 224_000), /no terminal chunk/);
  });
});
