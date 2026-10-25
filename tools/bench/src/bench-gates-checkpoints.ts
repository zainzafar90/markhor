import { KIB, MIB, atMost, mib, ms, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { Capture, CheckpointsResult, SnapshotRun } from "./scenario-checkpoints.ts";

const SMALL_START_MS = 150;
const LARGE_START_MS = 600;
const COLD_START_MS = 2_000;
const SMALL_END_MS = 300;
const GROWTH_LIMIT_MIB = 15;
const RSS_LIMIT_MIB = 32;

function times(captures: readonly Capture[]): number[] {
  return captures.map((capture) => capture.ms);
}

function label(run: SnapshotRun): string {
  return `${run.files.toLocaleString("en")}-file repo, 5 files changed`;
}

function p95Gate(name: string, samples: readonly number[], limit: number, ok: boolean): Gate {
  const p95 = percentile(samples, 0.95);

  return {
    scenario: "S19",
    name,
    target: `p95 ≤ ${limit} ms`,
    measured: `${ms(p95)} (${samples.length} turns)`,
    value: p95,
    kind: "server-once",
    pass: ok && atMost(p95, limit),
  };
}

/* the first start may be skipped (timed out); then the turn was not held */
function coldGate(run: SnapshotRun): Gate {
  const first = run.starts[0];
  const skipped = first?.status === "Missing";
  const value = first?.ms ?? Number.NaN;

  return {
    scenario: "S19",
    name: `Cold first start snapshot, ${run.files.toLocaleString("en")} files`,
    target: `≤ ${COLD_START_MS} ms or skipped`,
    measured: `${ms(value)}${skipped ? " (skipped)" : ""}`,
    value,
    kind: "server-once",
    pass: skipped || atMost(value, COLD_START_MS),
  };
}

function gitGate({ small, large }: CheckpointsResult): Gate {
  const grown = [small, large].map((run) => run.gitAfter.bytes - run.gitBefore.bytes);
  const entries = [small, large].map((run) => run.gitAfter.entries - run.gitBefore.entries);
  const bytes = grown.reduce((sum, value) => sum + Math.abs(value), 0);
  const files = entries.reduce((sum, value) => sum + Math.abs(value), 0);

  return {
    scenario: "S19",
    name: "Checkout .git growth after the turns (hard fail)",
    target: "0 bytes",
    measured: `${bytes} bytes, ${files} entries`,
    value: bytes + files,
    kind: "server-once",
    pass: bytes === 0 && files === 0,
  };
}

function growthGate({ growth }: CheckpointsResult): Gate {
  const size = growth.apparentBytes / MIB;

  return {
    scenario: "S19",
    name: `Store growth, ${growth.turns} turns of 5 files of 20 KiB`,
    target: `≤ ${GROWTH_LIMIT_MIB} MiB`,
    measured: `${size.toFixed(1)} MiB of bytes, ${mib(growth.blockBytes)} of disk blocks`,
    value: size,
    kind: "server-once",
    pass: atMost(size, GROWTH_LIMIT_MIB),
  };
}

function rssGate({ small, large }: CheckpointsResult): Gate {
  const growth = max([small.rssGrowthKib, large.rssGrowthKib]) / KIB;

  return {
    scenario: "S19",
    name: "Server RSS growth during snapshots",
    target: `≤ ${RSS_LIMIT_MIB} MiB`,
    measured: `${growth.toFixed(1)} MiB worst of both repos`,
    value: growth,
    kind: "server-once",
    pass: atMost(growth, RSS_LIMIT_MIB),
  };
}

/* skip the cold first one; the warm turns are the claim */
function warm(run: SnapshotRun): number[] {
  return times(run.starts.slice(1));
}

function allReady(run: SnapshotRun): boolean {
  return run.starts.slice(1).every((capture) => capture.status !== "Missing");
}

function medians(run: SnapshotRun): string {
  return `${ms(percentile(times(run.starts), 0.5))} start, ${ms(percentile(times(run.ends), 0.5))} end`;
}

export function checkpointGates(results: CheckpointsResult): Gate[] {
  const { small, large } = results;
  return [
    p95Gate(`Start snapshot, ${label(small)}`, warm(small), SMALL_START_MS, allReady(small)),
    p95Gate(`Start snapshot, ${label(large)}`, warm(large), LARGE_START_MS, allReady(large)),
    coldGate(large),
    p95Gate(`End snapshot recorded, ${label(small)}`, times(small.ends), SMALL_END_MS, true),
    growthGate(results),
    gitGate(results),
    rssGate(results),
  ];
}

export function checkpointNotes({ small, large }: CheckpointsResult): Note[] {
  return [
    { scenario: "S19", name: `Median, ${label(small)}`, value: medians(small) },
    { scenario: "S19", name: `Median, ${label(large)}`, value: medians(large) },
    {
      scenario: "S19",
      name: "Idle cost",
      value: "none: no watcher and no timer (S6 idle is unchanged)",
    },
  ];
}
