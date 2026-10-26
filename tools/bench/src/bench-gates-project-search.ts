import { KIB, atMost, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { Answer, ProjectSearchResult } from "./scenario-project-search.ts";

const COMMON_MS = 400;
const RARE_MS = 250;
const FIRST_MS = 1_500;
const RESPONSE_KIB = 256;
const RSS_LIMIT_MIB = 16;
const INDEX_MIB = 256;
const IDLE_CPU_MS = 50;

/* server round trip to the whole reply; paint time is the page's own */
function p95Gate(name: string, answers: readonly Answer[], limit: number): Gate {
  return onceWithin(
    "S26",
    name,
    answers.map((answer) => answer.ms),
    limit,
    "searches",
  );
}

function memoryGates(result: ProjectSearchResult): Gate[] {
  const growth = result.rssGrowthKib / KIB;
  const indexMib = result.indexRssKib / KIB;

  return [
    once(
      "S26",
      "Server RSS growth during searches (index built)",
      `≤ ${RSS_LIMIT_MIB} MiB`,
      `${growth.toFixed(1)} MiB`,
      growth,
      atMost(growth, RSS_LIMIT_MIB),
    ),
    once(
      "S26",
      "Server RSS added by the index (total cap)",
      `≤ ${INDEX_MIB} MiB`,
      `${indexMib.toFixed(1)} MiB`,
      indexMib,
      atMost(indexMib, INDEX_MIB),
    ),
    once(
      "S26",
      "Server CPU over a quiet window with the index live",
      `≤ ${IDLE_CPU_MS} ms`,
      `${result.idleCpuMs.toFixed(0)} ms in ${result.idleWindowMs / 1000} s`,
      result.idleCpuMs,
      atMost(result.idleCpuMs, IDLE_CPU_MS),
    ),
  ];
}

export function projectSearchGates(result: ProjectSearchResult): Gate[] {
  const label = `${result.files.toLocaleString("en")}-file repo`;
  const answers = [result.first, ...result.common, ...result.rare];
  const biggest = max(answers.map((answer) => answer.bytes)) / KIB;

  return [
    p95Gate(`Project search, common word, ${label}`, result.common, COMMON_MS),
    p95Gate(`Project search, rare word, ${label}`, result.rare, RARE_MS),
    once(
      "S26",
      "First search after server start (page cache not purged)",
      `≤ ${FIRST_MS} ms`,
      ms(result.first.ms),
      result.first.ms,
      atMost(result.first.ms, FIRST_MS),
    ),
    once(
      "S26",
      "Largest reply",
      `≤ ${RESPONSE_KIB} KiB`,
      `${biggest.toFixed(1)} KiB`,
      biggest,
      atMost(biggest, RESPONSE_KIB),
    ),
    ...memoryGates(result),
    once(
      "S26",
      "Child processes left after an aborted scan (hard fail)",
      "0",
      `${result.orphans} after ${result.aborts} aborts`,
      result.orphans,
      result.orphans === 0,
    ),
  ];
}

function median(answers: readonly Answer[]): string {
  return ms(
    percentile(
      answers.map((answer) => answer.ms),
      0.5,
    ),
  );
}

export function projectSearchNotes(result: ProjectSearchResult): Note[] {
  return [
    {
      scenario: "S26",
      name: "Median, common word / rare word",
      value: `${median(result.common)} / ${median(result.rare)}`,
    },
    {
      scenario: "S26",
      name: "Common word replies capped at 500 matches",
      value: `${result.common.filter((answer) => answer.capped).length} of ${result.common.length}`,
    },
    {
      scenario: "S26",
      name: "Replies marked partial (time or byte cap)",
      value: String(
        [result.first, ...result.common, ...result.rare].filter((a) => a.partial).length,
      ),
    },
    {
      scenario: "S26",
      name: "Replies marked indexing after the first (should be 0)",
      value: String([...result.common, ...result.rare].filter((a) => a.indexing).length),
    },
    {
      scenario: "S26",
      name: "Index build, first search until ready",
      value: `${ms(result.buildMs)} for ${result.files.toLocaleString("en")} files`,
    },
    {
      scenario: "S26",
      name: "First search answered by the scan fallback while the index built",
      value: String(result.first.indexing),
    },
    {
      scenario: "S26",
      name: "Idle cost",
      value: "no watcher; one 30 s reaper timer only while an index is live",
    },
  ];
}
