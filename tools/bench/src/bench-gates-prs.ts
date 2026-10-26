import { KIB, atMost, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import { BIG_FILES, CACHED_PRS } from "./scenario-prs-data.ts";
import type { PrsResult } from "./scenario-prs.ts";

const LIST_WARM_MS = 100;
const LIST_COLD_MS = 1_000;
const FIRST_PATCH_MS = 300;
const OPEN_CALLS = 6;
const RSS_GROWTH_MIB = 16;

function calls(name: string, count: number, limit: number, window: string): Gate {
  return once(
    "S29",
    name,
    `≤ ${limit} gh calls`,
    `${count} calls in ${window}`,
    count,
    atMost(count, limit),
  );
}

/* S29 from the wave 4 PR workspace spec; server side, engine-free */
export function prGates(result: PrsResult): Gate[] {
  const growthMib = result.rssGrowthKib / KIB;
  const gates: Gate[] = [
    onceWithin("S29", "PR list, cache warm", result.listWarmMs, LIST_WARM_MS, "reads"),
    onceWithin(
      "S29",
      "PR list, cold, fake gh with 300 ms latency",
      result.listColdMs,
      LIST_COLD_MS,
      "reads",
    ),
    onceWithin(
      "S29",
      `First patch of the ${BIG_FILES}-file PR, server side`,
      result.firstPatchMs,
      FIRST_PATCH_MS,
      "reads",
    ),
    calls("gh calls with the pane hidden", result.hiddenCalls, 0, `${result.hiddenSeconds} s`),
    once(
      "S29",
      `Server RSS growth, ${CACHED_PRS} cached PRs`,
      `≤ ${RSS_GROWTH_MIB} MiB`,
      `${growthMib.toFixed(1)} MiB`,
      growthMib,
      atMost(growthMib, RSS_GROWTH_MIB),
    ),
  ];

  if (result.openCalls !== null) {
    gates.push(
      calls(
        "gh calls with the pane open, checks passing",
        result.openCalls,
        OPEN_CALLS,
        `${result.openMinutes} min`,
      ),
    );
  }

  return gates;
}

export function prNotes(result: PrsResult): Note[] {
  const notes: Note[] = [
    {
      scenario: "S29",
      name: "Detail read, warm, server side p95",
      value: `${percentile(result.detailWarmMs, 0.95).toFixed(1)} ms`,
    },
    {
      scenario: "S29",
      name: "Not measured here",
      value:
        "detail painted after click and the 300-file list render (browser); both need a PR-aware browser scenario",
    },
  ];

  if (result.openCalls === null) {
    notes.push({
      scenario: "S29",
      name: "Open-pane gh calls",
      value: "the 10-minute trace does not run in --quick",
    });
  }

  return notes;
}
