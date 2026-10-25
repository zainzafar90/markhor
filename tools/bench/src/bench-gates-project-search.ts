import { KIB, atMost, ms, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { Answer, ProjectSearchResult } from "./scenario-project-search.ts";

const COMMON_MS = 400;
const RARE_MS = 250;
const FIRST_MS = 1_500;
const RESPONSE_KIB = 256;
const RSS_LIMIT_MIB = 16;

/* server round trip to the whole reply; paint time is the page's own */
function p95Gate(name: string, answers: readonly Answer[], limit: number): Gate {
  const p95 = percentile(
    answers.map((answer) => answer.ms),
    0.95,
  );

  return {
    scenario: "S26",
    name,
    target: `p95 ≤ ${limit} ms`,
    measured: `${ms(p95)} (${answers.length} searches)`,
    value: p95,
    kind: "server-once",
    pass: atMost(p95, limit),
  };
}

export function projectSearchGates(result: ProjectSearchResult): Gate[] {
  const label = `${result.files.toLocaleString("en")}-file repo`;
  const answers = [result.first, ...result.common, ...result.rare];
  const biggest = max(answers.map((answer) => answer.bytes)) / KIB;
  const growth = result.rssGrowthKib / KIB;

  return [
    p95Gate(`Project search, common word, ${label}`, result.common, COMMON_MS),
    p95Gate(`Project search, rare word, ${label}`, result.rare, RARE_MS),
    {
      scenario: "S26",
      name: "First search after server start (page cache not purged)",
      target: `≤ ${FIRST_MS} ms`,
      measured: ms(result.first.ms),
      value: result.first.ms,
      kind: "server-once",
      pass: atMost(result.first.ms, FIRST_MS),
    },
    {
      scenario: "S26",
      name: "Largest reply",
      target: `≤ ${RESPONSE_KIB} KiB`,
      measured: `${biggest.toFixed(1)} KiB`,
      value: biggest,
      kind: "server-once",
      pass: atMost(biggest, RESPONSE_KIB),
    },
    {
      scenario: "S26",
      name: "Server RSS growth during searches",
      target: `≤ ${RSS_LIMIT_MIB} MiB`,
      measured: `${growth.toFixed(1)} MiB`,
      value: growth,
      kind: "server-once",
      pass: atMost(growth, RSS_LIMIT_MIB),
    },
    {
      scenario: "S26",
      name: "git processes left after an aborted search (hard fail)",
      target: "0",
      measured: `${result.orphans} after ${result.aborts} aborts`,
      value: result.orphans,
      kind: "server-once",
      pass: result.orphans === 0,
    },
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
    { scenario: "S26", name: "Idle cost", value: "none: no index, no watcher, no timer" },
  ];
}
