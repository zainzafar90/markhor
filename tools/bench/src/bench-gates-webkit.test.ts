import assert from "node:assert/strict";
import { test } from "node:test";

import { MIB } from "./bench-gate-builders.ts";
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
