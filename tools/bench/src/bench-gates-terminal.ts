import { KIB, MIB, atMost, mib, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";

const ECHO_MS = 25;
const REATTACH_MS = 300;
const RSS_GROWTH_MIB = 8;
const IDLE_CPU_MS = 25;
const CHUNKS_LIMIT_BYTES = 300 * KIB;
const MAIN_GROWTH_BYTES = 512;
const KEPT_BYTES = MIB;

/* entry chunk gzip bytes before the terminal landed */
export const MAIN_GZIP_BASELINE = 224_542;

export type ChunkSizes = { terminalGzipBytes: number; mainGzipBytes: number; files: string[] };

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
};

const TERMINAL_CHUNK = /^terminal-[\w-]+\.(?:js|css)$/;

export function isTerminalChunk(name: string): boolean {
  return TERMINAL_CHUNK.test(name);
}

/* every terminal chunk added up; none found means the build changed */
export function chunkSizesOf(
  chunks: readonly { file: string; gzipBytes: number }[],
  mainGzipBytes: number,
): ChunkSizes {
  if (chunks.length === 0) {
    throw new Error("no terminal chunk in the web build; the size gate would pass on nothing");
  }

  return {
    terminalGzipBytes: chunks.reduce((sum, chunk) => sum + chunk.gzipBytes, 0),
    mainGzipBytes,
    files: chunks.map((chunk) => chunk.file),
  };
}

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

/* S41 server side and S18 terminal sizes; the paint legs are browser work */
export function terminalGates(result: TerminalMeasured): Gate[] {
  const { reattach, idle, chunks } = result;
  const mainGrowth = chunks.mainGzipBytes - MAIN_GZIP_BASELINE;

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
      `${(chunks.terminalGzipBytes / KIB).toFixed(1)} KiB in ${chunks.files.length} files`,
      chunks.terminalGzipBytes / KIB,
      atMost(chunks.terminalGzipBytes, CHUNKS_LIMIT_BYTES),
    ),
    once(
      "S18",
      "Main bundle growth from the terminal, gzip",
      `≤ ${MAIN_GROWTH_BYTES} B over ${MAIN_GZIP_BASELINE} B`,
      `${mainGrowth >= 0 ? "+" : ""}${mainGrowth} B`,
      mainGrowth,
      atMost(mainGrowth, MAIN_GROWTH_BYTES),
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
