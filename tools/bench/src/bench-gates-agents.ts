import { atMost, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { AgentsResult } from "./scenario-agents.ts";

const COLD_MS = 2_000;
const CACHED_MS = 100;
const UPDATE_LAG_MS = 500;

function callGate(name: string, calls: number, detail: string): Gate {
  return once("S45", name, "0 CLI calls", `${calls} CLI calls ${detail}`, calls, calls === 0);
}

export function agentsGates(result: AgentsResult): Gate[] {
  return [
    onceWithin("S45", "Agents page, cold: four CLIs probed", result.coldMs, COLD_MS, "opens"),
    onceWithin("S45", "Agents page, cached", result.cachedMs, CACHED_MS, "reads"),
    callGate("CLI calls by cached opens", result.cachedCalls, `in ${result.cachedMs.length} reads`),
    callGate("CLI calls while idle", result.idle.calls, `in ${result.idle.seconds} s`),
    onceWithin(
      "S45",
      "Update output behind the process",
      result.updateLagMs,
      UPDATE_LAG_MS,
      "lines",
      result.updateOutcome !== "running",
    ),
  ];
}

export function agentsNotes(result: AgentsResult): Note[] {
  return [
    {
      scenario: "S45",
      name: "CLI calls per forced open",
      value: `${result.callsPerRound} (version and sign-in of four agents, pi checks five providers)`,
    },
    {
      scenario: "S45",
      name: "Cold open p50 / max",
      value: `${ms(percentile(result.coldMs, 0.5))} / ${ms(max(result.coldMs))}`,
    },
    {
      scenario: "S45",
      name: "Update lag includes the page's 300 ms poll",
      value: `max ${ms(max(result.updateLagMs))}; ${atMost(max(result.updateLagMs), UPDATE_LAG_MS) ? "within" : "over"} ${UPDATE_LAG_MS} ms`,
    },
    {
      scenario: "S45",
      name: "Page paint",
      value: "not measured: this group runs no browser",
    },
  ];
}
