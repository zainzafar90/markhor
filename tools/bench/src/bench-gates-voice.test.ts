import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { chunkSizes, isChunkOf } from "./bench-gate-counts.ts";

import { MAIN_GZIP_BASELINE, voiceGates, type VoiceMeasured } from "./bench-gates-voice.ts";

function measured(overrides: Partial<VoiceMeasured> = {}): VoiceMeasured {
  return {
    derive: {
      p50Ms: 3,
      p95Ms: 4,
      texts: ["Some prose", "code, 1 line, skipped", "a table, 1 row"],
    },
    firstWordMs: Array.from({ length: 20 }, () => 40),
    idle: { speaks: 0, listeners: 0 },
    pieces: ["Some prose", "code, 1 line, skipped", "a table, 1 row"],
    escapeStopped: true,
    finishedCleanly: true,
    chunks: {
      gzipBytes: 6_000,
      mainGzipBytes: MAIN_GZIP_BASELINE,
      files: ["voice-read-aloud-button-a.js"],
    },
    ...overrides,
  };
}

const failing = (overrides: Partial<VoiceMeasured>): string[] =>
  voiceGates(measured(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("voice gates", () => {
  it("pass for a healthy run", () => {
    assert.deepEqual(failing({}), []);
  });

  it("fail when turning a 50 KB reply into speech takes over 5 ms", () => {
    assert.deepEqual(
      failing({ derive: { p50Ms: 6, p95Ms: 8, texts: ["Some prose", "code, 1 line, skipped"] } }),
      ["Reply to speakable text, 50 KB Markdown, p50"],
    );
  });

  it("fail when the first word comes later than 400 ms at p95", () => {
    const slow = Array.from({ length: 20 }, (_, index) => (index < 18 ? 40 : 900));

    assert.equal(failing({ firstWordMs: slow }).length, 1);
  });

  it("fail when the voice or a listener is alive while nothing is read", () => {
    assert.deepEqual(failing({ idle: { speaks: 0, listeners: 1 } }), [
      "Voice calls or listeners alive while nothing is read",
    ]);
  });

  it("fail when code, tables, addresses or markup reach the speaker", () => {
    for (const piece of ["```ts", "| a | b |", "see https://x.y", "a **bold** word", "use `x`"]) {
      assert.deepEqual(failing({ pieces: [piece, "code, 1 line, skipped"] }), [
        "No code, table, link address or markup is spoken",
      ]);
    }
  });

  it("fail when nothing was spoken at all, so an empty run cannot pass", () => {
    assert.deepEqual(failing({ pieces: [] }), ["No code, table, link address or markup is spoken"]);
  });

  it("fail when a 50 KB reply speaks markup or skips code without saying so", () => {
    const loud = { p50Ms: 3, p95Ms: 4, texts: ["```ts"] };
    const quiet = { p50Ms: 3, p95Ms: 4, texts: ["Plain words only"] };

    assert.ok(
      failing({ derive: loud }).includes("No code, table, link address or markup is spoken"),
    );
    assert.deepEqual(failing({ derive: quiet }), ["Skipped code and tables are announced"]);
  });

  it("fail when Escape leaves the voice running or a reply never ends", () => {
    assert.deepEqual(failing({ escapeStopped: false }), ["Escape stops the voice"]);
    assert.deepEqual(failing({ finishedCleanly: false }), [
      "Every piece of a reply is spoken in order, then it ends",
    ]);
  });

  it("fail when the lazy chunk passes 20 KiB or the main bundle grows past 512 B", () => {
    const big = { gzipBytes: 21 * 1024, mainGzipBytes: MAIN_GZIP_BASELINE, files: ["v.js"] };
    const grown = {
      gzipBytes: 6_000,
      mainGzipBytes: MAIN_GZIP_BASELINE + 513,
      files: ["v.js"],
    };

    assert.deepEqual(failing({ chunks: big }), ["Voice chunks, gzip"]);
    assert.deepEqual(failing({ chunks: grown }), ["Main bundle growth from voice, gzip"]);
  });
});

describe("voice chunks", () => {
  it("are the files named voice-*", () => {
    assert.equal(isChunkOf("voice", "voice-read-aloud-button-Ab12.js"), true);
    assert.equal(isChunkOf("voice", "voice-read-aloud-button-Ab12.css"), true);
    assert.equal(isChunkOf("voice", "terminal-pane-a.js"), false);
    assert.equal(isChunkOf("voice", "revoice-a.js"), false);
  });

  it("refuse to pass when the build has none", () => {
    assert.throws(() => chunkSizes("voice", [], 1), /no voice chunk/);
  });

  it("add up every file", () => {
    const sizes = chunkSizes(
      "voice",
      [
        { file: "voice-a.js", gzipBytes: 100 },
        { file: "voice-a.css", gzipBytes: 20 },
      ],
      5,
    );

    assert.deepEqual(sizes, {
      gzipBytes: 120,
      mainGzipBytes: 5,
      files: ["voice-a.js", "voice-a.css"],
    });
  });
});
