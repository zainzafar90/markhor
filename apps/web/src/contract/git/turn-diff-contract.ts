import { fail, readExact, readTag, readUuid, type Reader } from "../contract-reader.ts";
import { readTurnFile, type TurnFile } from "./turn-patch-contract.ts";

const STATES = ["ready", "running", "stand_in", "unfinished", "not_saved", "dropped"] as const;
const REASONS = ["not_git", "no_project", "timed_out", "too_big", "failed"] as const;

export type TurnState = (typeof STATES)[number];

export type HeadMove = { from: string; to: string };

export type TurnSummary = {
  run_id: string;
  number: number;
  prompt: string;
  state: TurnState;
  reason: (typeof REASONS)[number] | null;
  /* a start tree exists, whatever state says */
  start_saved: boolean;
  files: number;
  added: number;
  deleted: number;
  skipped: number;
  head_moved: HeadMove | null;
};

export type TurnList = {
  environment_id: string;
  conversation_id: string;
  turns: TurnSummary[];
};

export type TurnUntil = { kind: "end" } | { kind: "run"; run_id: string } | { kind: "now" };

export type TurnDiffReply = {
  environment_id: string;
  conversation_id: string;
  from_run_id: string;
  until: TurnUntil;
  stands_in: boolean;
  head_moved: HeadMove | null;
  /* end tree; now-diff patches read against it */
  tree: string;
  files: TurnFile[];
  total_files: number;
  additions: number;
  deletions: number;
  truncated: boolean;
  skipped: string[];
  skipped_total: number;
};

function readHeadMove(reader: Reader, path: string): HeadMove | null {
  const value = reader.raw("head_moved");

  if (value === null) {
    return null;
  }

  const move = readExact(value, `${path}.head_moved`, ["from", "to"]);

  return { from: move.str("from"), to: move.str("to") };
}

/* older servers omit it; state decides then */
function readStartSaved(turn: Reader): boolean {
  if (turn.raw("start_saved") !== undefined) {
    return turn.bool("start_saved");
  }

  const state = turn.oneOf("state", STATES);

  return state !== "not_saved" && state !== "dropped";
}

function readSummary(value: unknown, path: string): TurnSummary {
  const turn = readExact(value, path, [
    "run_id",
    "number",
    "prompt",
    "state",
    "reason",
    "files",
    "added",
    "deleted",
    "skipped",
    "head_moved",
  ]);

  return {
    run_id: readUuid(turn, "run_id"),
    number: turn.uint("number"),
    prompt: turn.str("prompt"),
    state: turn.oneOf("state", STATES),
    reason: turn.nullableOneOf("reason", REASONS),
    start_saved: readStartSaved(turn),
    files: turn.uint("files"),
    added: turn.uint("added"),
    deleted: turn.uint("deleted"),
    skipped: turn.uint("skipped"),
    head_moved: readHeadMove(turn, path),
  };
}

export function readTurnList(value: unknown): TurnList {
  const list = readExact(value, "turn_list", ["environment_id", "conversation_id", "turns"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    conversation_id: readUuid(list, "conversation_id"),
    turns: list.list("turns").map((item, index) => readSummary(item, `turns[${index}]`)),
  };
}

function readUntil(value: unknown, path: string): TurnUntil {
  const kind = readTag(value, path, "kind");

  switch (kind) {
    case "end":
    case "now": {
      readExact(value, path, ["kind"]);

      return { kind };
    }
    case "run": {
      const run = readExact(value, path, ["kind", "run_id"]);

      return { kind, run_id: readUuid(run, "run_id") };
    }
    default: {
      return fail(`${path}.kind`, `unknown turn end "${kind}"`);
    }
  }
}

export function readTurnDiffReply(value: unknown): TurnDiffReply {
  const diff = readExact(value, "turn_diff", [
    "environment_id",
    "conversation_id",
    "from_run_id",
    "until",
    "stands_in",
    "head_moved",
    "tree",
    "files",
    "total_files",
    "additions",
    "deletions",
    "truncated",
    "skipped",
    "skipped_total",
  ]);

  return {
    environment_id: readUuid(diff, "environment_id"),
    conversation_id: readUuid(diff, "conversation_id"),
    from_run_id: readUuid(diff, "from_run_id"),
    until: readUntil(diff.raw("until"), "turn_diff.until"),
    stands_in: diff.bool("stands_in"),
    head_moved: readHeadMove(diff, "turn_diff"),
    tree: diff.str("tree"),
    files: diff.list("files").map((item, index) => readTurnFile(item, `turn_diff.files[${index}]`)),
    total_files: diff.uint("total_files"),
    additions: diff.uint("additions"),
    deletions: diff.uint("deletions"),
    truncated: diff.bool("truncated"),
    skipped: diff
      .list("skipped")
      .map((item, index) => readPathItem(item, `turn_diff.skipped[${index}]`)),
    skipped_total: diff.uint("skipped_total"),
  };
}

function readPathItem(value: unknown, path: string): string {
  return typeof value === "string" ? value : fail(path, "expected string");
}
