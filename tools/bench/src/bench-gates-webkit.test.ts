import assert from "node:assert/strict";
import { test } from "node:test";

import { MIB } from "./bench-gate-builders.ts";
import { parseFootprint } from "./bench-engine-memory.ts";
import { webkitGates, webviewNotes } from "./bench-gates-webkit.ts";
import type { WebviewOutcome } from "./bench-webview-footprint.ts";

const cold = { snapshotPhases: ["syncing"] };

const measured = (end: number): WebviewOutcome => ({
  kind: "measured",
  stream: {
    a: { warmup: 100 * MIB, end: 120 * MIB },
    b: { warmup: 100 * MIB, end: 120 * MIB },
    switching: {
      warmup: 100 * MIB,
      end: end * MIB,
      warmupGraphics: 0,
      endGraphics: 0,
      cyclesDone: 100,
      cyclesPlanned: 100,
    },
  },
});

test("not measurable gives no footprint gate and a visible note", () => {
  const outcome: WebviewOutcome = { kind: "unmeasurable", why: "no system WKWebView on linux" };

  assert.equal(webkitGates({ cold } as never, outcome).length, 1);
  assert.match(webviewNotes(outcome)[0]?.value ?? "", /NOT MEASURABLE/);
});

test("WKWebView growth within 35 MiB passes, beyond fails", () => {
  const pass = webkitGates({ cold } as never, measured(130));
  const fail = webkitGates({ cold } as never, measured(140));

  assert.equal(pass.at(-1)?.pass, true);
  assert.equal(fail.at(-1)?.pass, false);
  assert.equal(pass.length, 4);
});

test("compositor buffer swings do not count as growth", () => {
  const outcome = measured(300);

  if (outcome.kind === "measured") {
    outcome.stream.switching.warmupGraphics = 80 * MIB;
    outcome.stream.switching.endGraphics = 270 * MIB;
  }

  assert.equal(webkitGates({ cold } as never, outcome).at(-1)?.pass, true);
});

test("footprint output splits the graphics buffers from the total", () => {
  const out = [
    "com.apple.WebKit.WebContent [1]: 64-bit    Footprint: 286966432 B (16384 bytes per page)",
    "      Dirty         Clean   Reclaimable    Regions    Category",
    "272220160 B           0 B    56328192 B         31    Owned physical footprint (unmapped) (graphics)",
    "  7110656 B           0 B     2949120 B          5    WebKit malloc",
  ].join("\n");

  assert.deepEqual(parseFootprint(out), { total: 286966432, graphics: 272220160 });
  assert.equal(parseFootprint("nothing"), null);
});
