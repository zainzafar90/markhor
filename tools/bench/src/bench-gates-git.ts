import { ms, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { GitResult } from "./scenario-git.ts";

const STATUS_P95_MS = 150;
const REFRESH_MS = 2_000;
const PROGRESS_P95_MS = 200;

function p95Gate(name: string, samples: readonly number[], limit: number): Gate {
  const p95 = percentile(samples, 0.95);

  return {
    scenario: "S23",
    name,
    target: `≤ ${limit} ms p95`,
    measured: `${ms(p95)} (${samples.length} samples)`,
    value: p95,
    kind: "server-once",
    pass: Number.isFinite(p95) && p95 <= limit,
  };
}

/* S23 from the wave 3 git actions spec; server side, engine-free */
export function gitGates(result: GitResult): Gate[] {
  const worstRefresh = max(result.refreshMs);

  return [
    p95Gate(
      `Status read, ${result.files.toLocaleString("en")}-file repo, no fetch`,
      result.statusMs,
      STATUS_P95_MS,
    ),
    {
      scenario: "S23",
      name: "Refresh with fetch against a local bare remote, worst run",
      target: `≤ ${REFRESH_MS} ms`,
      measured: `${ms(worstRefresh)} (${result.refreshMs.length} runs)`,
      value: worstRefresh,
      kind: "server-once",
      pass: Number.isFinite(worstRefresh) && worstRefresh <= REFRESH_MS,
    },
    p95Gate(
      "Status read while a refresh is in flight (the bar never waits for the fetch)",
      result.statusDuringRefreshMs,
      STATUS_P95_MS,
    ),
    p95Gate(
      "Commit sent → first git.progress on the event stream (server side)",
      result.firstProgressMs,
      PROGRESS_P95_MS,
    ),
  ];
}

const p50 = (samples: readonly number[]) => ms(percentile(samples, 0.5));

export function gitNotes(result: GitResult): Note[] {
  return [
    { scenario: "S23", name: "Status read p50", value: p50(result.statusMs) },
    { scenario: "S23", name: "Refresh p50", value: p50(result.refreshMs) },
    { scenario: "S23", name: "Progress p50", value: p50(result.firstProgressMs) },
    {
      scenario: "S23",
      name: "Not measured here",
      value: "browser paint of the progress row; idle bar hidden (0 calls, 0 timers) via S6 trace",
    },
  ];
}
