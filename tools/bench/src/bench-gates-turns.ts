import { mib } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import type { Series } from "./bench-turns-sample.ts";
import { TURN_RATE, TURN_SECONDS, type TurnsResult } from "./scenario-turns.ts";

const SCENARIO = "S58";

export function seconds(value: number): string {
  return `${value.toFixed(2)} s`;
}

/* first, peak and last sampled bytes */
export function memoryLine(series: Series | null): string {
  if (series === null) {
    return "no samples";
  }

  return `start ${mib(series.first)}, peak ${mib(series.peak)}, end ${mib(series.last)}`;
}

function optional(value: number | null): string {
  return value === null ? "not measured on this engine" : seconds(value);
}

function note(name: string, value: string): Note {
  return { scenario: SCENARIO, name, value };
}

/* informational: no hard gate on a machine-dependent total */
export function turnsNotes(result: TurnsResult): Note[] {
  const words = TURN_SECONDS * TURN_RATE;

  return [
    note(
      "Turn shape",
      `${result.turns} turns in one chat; each: typed prompt, 2 tools, ~${words} words of markdown with code at ${TURN_RATE}/s; wall ${result.wallSeconds.toFixed(0)} s`,
    ),
    note("Client CPU, page process, all turns", seconds(result.clientCpuSeconds)),
    note("Client CPU, GPU-side processes", seconds(result.gpuCpuSeconds)),
    note("Client main-thread busy (TaskDuration)", optional(result.mainThreadSeconds)),
    note("Client script time (ScriptDuration)", optional(result.scriptSeconds)),
    note("Client footprint, page process", memoryLine(result.footprint)),
    note("Client RSS, page process", memoryLine(result.rss)),
    note(
      "Client JS heap",
      result.jsHeap === null ? "not measured on this engine" : memoryLine(result.jsHeap),
    ),
    note("Server CPU, same run", seconds(result.serverCpuSeconds)),
    note("Server RSS", memoryLine(result.serverRss)),
  ];
}
