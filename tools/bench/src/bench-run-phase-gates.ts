import type { Run } from "./bench-composer.ts";
import type { Engine } from "./bench-engine.ts";
import { evaluateGates, type Results } from "./bench-gates.ts";
import { findAndStripGates, findNotes } from "./bench-gates-find.ts";
import { followGates } from "./bench-gates-follow.ts";
import { layoutGates } from "./bench-gates-layout.ts";
import { switchingGates } from "./bench-gates-switching.ts";
import { engineNotes, reconnectGate, webkitGates, webviewNotes } from "./bench-gates-webkit.ts";
import { describeRun } from "./bench-notes.ts";
import type { WebviewOutcome } from "./bench-webview-footprint.ts";

export function phaseGates(engine: Engine, results: Results, webview: WebviewOutcome): Run {
  const gates = [
    ...evaluateGates(results),
    ...switchingGates(results),
    ...followGates({
      follow: results.follow,
      sent: results.sendFollow,
      probe: results.probeCheck,
      reflow: results.reflowFollow,
    }),
    ...layoutGates(results.resizeSweep),
    ...findAndStripGates(results),
    reconnectGate(results),
  ];

  return {
    gates,
    own: engine === "webkit" ? webkitGates(results, webview) : [],
    notes: [
      ...describeRun(results),
      ...findNotes(results),
      ...engineNotes(engine, results),
      ...(engine === "webkit" ? webviewNotes(webview) : []),
    ],
    results,
  };
}
