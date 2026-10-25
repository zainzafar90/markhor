import { KIB, atMost, ms, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import { BIG_TURN_FILES, type Timed, type TurnDiffsResult } from "./scenario-turn-diffs.ts";

const ROWS_MS = 100;
const BIG_TURN_MS = 150;
const SO_FAR_MS = 150;
const LIST_KIB = 64;

function p95(reads: readonly Timed[]): number {
  return percentile(
    reads.map((read) => read.ms),
    0.95,
  );
}

function timing(name: string, reads: readonly Timed[], limit: number): Gate {
  const value = p95(reads);

  return {
    scenario: "S22",
    name,
    target: `p95 ≤ ${limit} ms`,
    measured: `${ms(value)} (${reads.length} reads)`,
    value,
    kind: "server-once",
    pass: atMost(value, limit),
  };
}

export function turnDiffGates(result: TurnDiffsResult): Gate[] {
  const first = result.bigTurn[0];
  const size = (first?.bytes ?? Number.NaN) / KIB;

  return [
    timing(`Turn rows, ${result.turns}-turn chat (stored rows, no git)`, result.rows, ROWS_MS),
    timing(
      `Open a ${BIG_TURN_FILES}-file diff to now (folder read, list and patches)`,
      result.bigTurn,
      BIG_TURN_MS,
    ),
    timing(
      `"So far" on the ${result.files.toLocaleString("en")}-file repo`,
      result.soFar,
      SO_FAR_MS,
    ),
    {
      scenario: "S22",
      name: `First response, ${BIG_TURN_FILES}-file diff (patches included)`,
      target: `≤ ${LIST_KIB} KiB`,
      measured: `${size.toFixed(1)} KiB`,
      value: size,
      kind: "server-once",
      pass: atMost(size, LIST_KIB),
    },
  ];
}

export function turnDiffNotes(result: TurnDiffsResult): Note[] {
  return [
    {
      scenario: "S22",
      name: "Same reply with patches cut out",
      value: `${(result.bigTurnListBytes / KIB).toFixed(1)} KiB`,
    },
    {
      scenario: "S22",
      name: "Method",
      value:
        "client-side fetch time over loopback; reads after the last turn, edits made between turns",
    },
  ];
}
