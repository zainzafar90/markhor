import type { Engine } from "./bench-engine.ts";
import { KIB, ms, type Gate, type Results } from "./bench-gates.ts";
import { percentile } from "./bench-stats.ts";
import type { Note } from "./bench-notes.ts";

const MIB = KIB * KIB;
/* 660 MiB measured in the WKWebView window */
const FOOTPRINT_BUDGET_MIB = 700;
/* 17 MiB Chrome growth, twice for slack */
const GROWTH_BUDGET_MIB = 35;

function mib(bytes: number): string {
  return `${(bytes / MIB).toFixed(1)} MiB`;
}

function peakGate(who: string, before: number, after: number): Gate {
  const peak = Math.max(before, after);

  return {
    scenario: "S3",
    name: `Client ${who} WebContent footprint, warm-up and end of 5 streams`,
    target: `≤ ${FOOTPRINT_BUDGET_MIB} MiB`,
    measured: `${mib(peak)} (${mib(before)} → ${mib(after)})`,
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
    pass: used > 0,
  };
}

/* WebKit only: footprint for JS heap, snapshot use */
export function webkitGates(results: Pick<Results, "stream" | "cold">): Gate[] {
  const { clients, switching } = results.stream;
  const growth = switching.heapAtEnd - switching.heapAfterWarmup;

  return [
    snapshotGate(results.cold.snapshotPhases),
    peakGate("A", clients.a.heapAfterWarmup, clients.a.heapAtEnd),
    peakGate("B", clients.b.heapAfterWarmup, clients.b.heapAtEnd),
    {
      scenario: "S4",
      name: `WebContent footprint growth after ${switching.cyclesDone} cycles`,
      target: `≤ +${GROWTH_BUDGET_MIB} MiB`,
      measured: `${mib(switching.heapAfterWarmup)} → ${mib(switching.heapAtEnd)} (${growth >= 0 ? "+" : ""}${mib(growth)})`,
      pass: switching.heapAfterWarmup > 0 && growth <= GROWTH_BUDGET_MIB * MIB,
    },
  ];
}

/* the client's own connect timeout */
const CONNECT_TIMEOUT_MS = 30_000;

/* offline edge case: the ratio to Chrome is the real check */
export function reconnectGate(results: Pick<Results, "stream">): Gate {
  const p95 = percentile(results.stream.switching.reconnectMs, 0.95);

  return {
    scenario: "S4",
    name: "Proxy cut → connected again p95, under load",
    target: `≤ ${CONNECT_TIMEOUT_MS} ms`,
    measured: `${ms(p95)} (${results.stream.switching.reconnectMs.length} cycles)`,
    pass: Number.isFinite(p95) && p95 <= CONNECT_TIMEOUT_MS,
  };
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
