import type { Engine } from "./bench-engine.ts";
import { KIB, mib, MIB, timing, type Gate } from "./bench-gate-builders.ts";
import type { Results } from "./bench-gates.ts";
import { percentile } from "./bench-stats.ts";
import type { Note } from "./bench-notes.ts";
import type { WebviewOutcome } from "./bench-webview-footprint.ts";
import type { WebviewStream } from "./bench-wkwebview-stream.ts";

/* 660 MiB measured in the WKWebView window */
const FOOTPRINT_BUDGET_MIB = 700;
/* 17 MiB Chrome growth, twice for slack */
const GROWTH_BUDGET_MIB = 35;

function peakGate(who: string, before: number, after: number): Gate {
  const peak = Math.max(before, after);

  return {
    scenario: "S3",
    name: `Client ${who} WebContent footprint in WKWebView, warm-up and end of 5 streams`,
    target: `≤ ${FOOTPRINT_BUDGET_MIB} MiB`,
    measured: `${mib(peak)} (${mib(before)} → ${mib(after)})`,
    value: peak / MIB,
    kind: "footprint",
    pass: Number.isFinite(peak) && peak > 0 && peak <= FOOTPRINT_BUDGET_MIB * MIB,
  };
}

/* IndexedDB edge case: the reopen must use it */
function snapshotGate(phases: readonly string[]): Gate {
  const used = phases.filter((phase) => phase === "syncing").length;

  return {
    scenario: "S6",
    name: "Reopens whose first paint was the IndexedDB snapshot",
    target: "≥ 1 of the runs",
    measured: `${used} of ${phases.length} (phases: ${phases.join(", ")})`,
    value: used,
    kind: "check",
    pass: used > 0,
  };
}

/* the compositor buffers swing 200 MiB with repaint, not with cycles */
function growthGate(switching: WebviewStream["switching"]): Gate {
  const { cyclesDone: done, warmup, end, warmupGraphics, endGraphics } = switching;
  const before = warmup - warmupGraphics;
  const after = end - endGraphics;
  const growth = after - before;

  return {
    scenario: "S4",
    name: `WebContent footprint growth in WKWebView after ${done} cycles, without compositor buffers`,
    target: `≤ +${GROWTH_BUDGET_MIB} MiB`,
    measured:
      `${mib(before)} → ${mib(after)} (${growth >= 0 ? "+" : ""}${mib(growth)}); ` +
      `with them ${mib(warmup)} → ${mib(end)}`,
    value: growth / MIB,
    kind: "footprint",
    pass: before > 0 && growth <= GROWTH_BUDGET_MIB * MIB,
  };
}

/* WebKit only: snapshot use, footprint from the system WKWebView alone */
export function webkitGates(results: Pick<Results, "cold">, webview: WebviewOutcome): Gate[] {
  const gates = [snapshotGate(results.cold.snapshotPhases)];

  if (webview.kind === "unmeasurable") {
    return gates;
  }

  const { a, b, switching } = webview.stream;

  return [
    ...gates,
    peakGate("A", a.warmup, a.end),
    peakGate("B", b.warmup, b.end),
    growthGate(switching),
  ];
}

/* a footprint gate that cannot run must show in the report */
export function webviewNotes(webview: WebviewOutcome): Note[] {
  if (webview.kind === "measured") {
    const { cyclesDone, cyclesPlanned } = webview.stream.switching;

    return [
      {
        scenario: "S4",
        name: "Switch and reconnect cycles done in WKWebView",
        value: `${cyclesDone} of ${cyclesPlanned}`,
      },
    ];
  }

  return [
    {
      scenario: "S3",
      name: "WebKit footprint gates (S3 A, B and S4 growth)",
      value: `NOT MEASURABLE: ${webview.why}; Playwright WebKit rows are harness-inflated, not a gate`,
    },
  ];
}

/* the client's own connect timeout */
const CONNECT_TIMEOUT_MS = 30_000;

/* offline edge case; ratio to Chrome decides */
export function reconnectGate(results: Pick<Results, "stream">): Gate {
  const { reconnectMs } = results.stream.switching;

  return timing(
    "S4",
    "Proxy cut → connected again p95, under load",
    percentile(reconnectMs, 0.95),
    CONNECT_TIMEOUT_MS,
    `(${reconnectMs.length} cycles)`,
  );
}

/* how this engine measured what differs */
export function engineNotes(engine: Engine, results: Pick<Results, "stream">): Note[] {
  const { catchup } = results.stream;
  const cdp = catchup.cdpReconnectBytes;

  return [
    {
      scenario: "S5",
      name: "Reconnect bytes, CDP body count (cross-check of the proxy)",
      value: cdp === null ? `n/a on ${engine}` : `${(cdp / KIB).toFixed(1)} KiB`,
    },
  ];
}
