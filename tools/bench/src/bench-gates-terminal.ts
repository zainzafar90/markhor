import { KIB, MIB, atMost, mib, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { ChunkSizes } from "./bench-gate-counts.ts";
import { isolationVerdict, type Isolation } from "./bench-lazy-isolation.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";

const ECHO_MS = 25;
const REATTACH_MS = 300;
const RSS_GROWTH_MIB = 8;
const IDLE_CPU_MS = 25;
const CHUNKS_LIMIT_BYTES = 300 * KIB;
const KEPT_BYTES = MIB;

/* literals only the lazy terminal pane carries */
export const TERMINAL_MARKERS = [
  "A program is still running in this shell",
  "Devices that may use terminals",
] as const;

export type TerminalMeasured = {
  echoMs: number[];
  reattach: { firstSnapshotMs: number; snapshotBytes: number };
  flood: {
    bytes: number;
    seconds: number;
    cpuMs: number;
    rssBeforeKib: number;
    rssPeakKib: number;
    maxGapMs: number;
    shellAnswersAfter: boolean;
  };
  idle: { seconds: number; cpuMs: number; events: number };
  chunks: ChunkSizes;
  isolation: Isolation;
};

function floodGates(flood: TerminalMeasured["flood"]): Gate[] {
  const cores = flood.cpuMs / (flood.seconds * 1_000);
  const growthKib = flood.rssPeakKib - flood.rssBeforeKib;

  return [
    once(
      "S41",
      "Flood cpu, server process, loopback",
      "≤ 1 core average",
      `${cores.toFixed(2)} cores over ${flood.seconds.toFixed(1)} s`,
      cores,
      atMost(cores, 1),
    ),
    once(
      "S41",
      "Flood resident memory growth, one terminal",
      `≤ ${RSS_GROWTH_MIB} MiB`,
      `${(growthKib / KIB).toFixed(1)} MiB`,
      growthKib / KIB,
      atMost(growthKib / KIB, RSS_GROWTH_MIB),
    ),
    once(
      "S41",
      "Shell answers after the flood",
      "answers",
      flood.shellAnswersAfter ? "answered" : "no answer",
      flood.shellAnswersAfter ? 1 : 0,
      flood.shellAnswersAfter,
    ),
  ];
}

/* paint legs need a browser */
export function terminalGates(result: TerminalMeasured): Gate[] {
  const { reattach, idle, chunks } = result;
  const isolation = isolationVerdict(result.isolation);

  return [
    onceWithin(
      "S41",
      "Keystroke to echo, loopback, server side",
      result.echoMs,
      ECHO_MS,
      "keystrokes",
    ),
    once(
      "S41",
      "Reattach with 1 MiB kept, first snapshot",
      `≤ ${REATTACH_MS} ms, ≥ 1 MiB`,
      `${ms(reattach.firstSnapshotMs)}, ${mib(reattach.snapshotBytes)}`,
      reattach.firstSnapshotMs,
      atMost(reattach.firstSnapshotMs, REATTACH_MS) && reattach.snapshotBytes >= KEPT_BYTES,
    ),
    ...floodGates(result.flood),
    once(
      "S41",
      "Idle open terminal, server cpu and events",
      `≤ ${IDLE_CPU_MS} ms cpu, 0 events`,
      `${idle.cpuMs.toFixed(0)} ms cpu, ${idle.events} events in ${idle.seconds} s`,
      idle.cpuMs,
      atMost(idle.cpuMs, IDLE_CPU_MS) && idle.events === 0,
    ),
    once(
      "S18",
      "Terminal chunks, gzip",
      "≤ 300 KiB",
      `${(chunks.gzipBytes / KIB).toFixed(1)} KiB in ${chunks.files.length} files`,
      chunks.gzipBytes / KIB,
      atMost(chunks.gzipBytes, CHUNKS_LIMIT_BYTES),
    ),
    once(
      "S18",
      "The terminal stays out of the first load",
      "no terminal string in the entry or its preloads",
      isolation.ok ? "no terminal string in the entry or its preloads" : isolation.said,
      isolation.ok ? 1 : 0,
      isolation.ok,
    ),
  ];
}

export function terminalNotes(result: TerminalMeasured): Note[] {
  const { flood } = result;

  return [
    {
      scenario: "S41",
      name: "Not measured here",
      value:
        "keystroke to paint, reattach first paint and frame gaps in a browser, and the tailnet legs; echo is POST start to the SSE event over loopback",
    },
    {
      scenario: "S41",
      name: "Echo p50 / p95",
      value: `${percentile(result.echoMs, 0.5).toFixed(1)} / ${percentile(result.echoMs, 0.95).toFixed(1)} ms`,
    },
    {
      scenario: "S41",
      name: "Flood",
      value: `${(flood.bytes / 1e6).toFixed(0)} MB in ${flood.seconds.toFixed(1)} s, longest wait between events ${flood.maxGapMs.toFixed(0)} ms`,
    },
    {
      scenario: "S41",
      name: "Cpu clock",
      value: "ps cputime (centiseconds on macOS) or /proc ticks; other builds were not detected",
    },
  ];
}
