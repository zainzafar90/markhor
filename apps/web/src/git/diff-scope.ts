import type { TurnSummary, TurnUntil } from "../contract/turn-diff-contract.ts";

/* where a turn diff stops; "same" follows the turn: its end, or now while it runs */
export type Through = { kind: "same" } | { kind: "run"; runId: string } | { kind: "now" };

export type DiffScope =
  | { kind: "all" }
  | { kind: "latest" }
  | { kind: "turn"; runId: string; through: Through };

export type ResolvedScope =
  | { kind: "all" }
  | { kind: "none" }
  | { kind: "turn"; turn: TurnSummary; until: TurnUntil };

export const ALL_SCOPE: DiffScope = { kind: "all" };

function untilOf(turn: TurnSummary, through: Through): TurnUntil {
  switch (through.kind) {
    case "run": {
      return { kind: "run", run_id: through.runId };
    }
    case "now": {
      return { kind: "now" };
    }
    case "same": {
      return turn.state === "running" ? { kind: "now" } : { kind: "end" };
    }
  }
}

/* the turn a scope names right now, if the chat has it */
export function resolveScope(scope: DiffScope, turns: readonly TurnSummary[]): ResolvedScope {
  if (scope.kind === "all") {
    return scope;
  }

  const turn =
    scope.kind === "latest" ? turns.at(-1) : turns.find((found) => found.run_id === scope.runId);

  if (turn === undefined) {
    return { kind: "none" };
  }

  const through: Through = scope.kind === "latest" ? { kind: "same" } : scope.through;

  return { kind: "turn", turn, until: untilOf(turn, through) };
}

/* the newest turn is "So far" while it runs */
export function latestLabel(turns: readonly TurnSummary[]): string {
  return turns.at(-1)?.state === "running" ? "So far" : "Latest turn";
}

/* a key that tells two stops apart in a query key */
export function untilKey(until: TurnUntil): string {
  return until.kind === "run" ? until.run_id : until.kind;
}

/* turns newest first, as the picker lists them */
export function newestFirst(turns: readonly TurnSummary[]): TurnSummary[] {
  return turns.toReversed();
}

/* later turns a range can run through */
export function laterTurns(turns: readonly TurnSummary[], runId: string): TurnSummary[] {
  const at = turns.findIndex((turn) => turn.run_id === runId);

  return at < 0 ? [] : turns.slice(at + 1).filter((turn) => turn.state !== "running");
}

/* picker option values */
export const TURN_PREFIX = "turn:";
export const RUN_PREFIX = "run:";

export function scopeValue(scope: DiffScope): string {
  return scope.kind === "turn" ? `${TURN_PREFIX}${scope.runId}` : scope.kind;
}

export function throughValue(through: Through): string {
  return through.kind === "run" ? `${RUN_PREFIX}${through.runId}` : through.kind;
}

export function parseScope(value: string): DiffScope {
  if (value.startsWith(TURN_PREFIX)) {
    return { kind: "turn", runId: value.slice(TURN_PREFIX.length), through: { kind: "same" } };
  }

  return value === "latest" ? { kind: "latest" } : ALL_SCOPE;
}

export function parseThrough(value: string): Through {
  if (value.startsWith(RUN_PREFIX)) {
    return { kind: "run", runId: value.slice(RUN_PREFIX.length) };
  }

  return value === "now" ? { kind: "now" } : { kind: "same" };
}
