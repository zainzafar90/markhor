import type { TurnState, TurnSummary, TurnUntil } from "../contract/git/turn-diff-contract.ts";

/* "same" follows the turn: end, or now running */
export type Through = { kind: "same" } | { kind: "run"; runId: string } | { kind: "now" };

export type DiffScope =
  | { kind: "all" }
  | { kind: "chat" }
  | { kind: "latest" }
  /* file: opens expanded and scrolled to */
  | { kind: "turn"; runId: string; through: Through; file?: string };

/* endsAt: last turn number; null reads to now */
export type ChatSpan = { endsAt: number | null };

export type ResolvedScope =
  | { kind: "all" }
  | { kind: "none" }
  | { kind: "turn"; turn: TurnSummary; until: TurnUntil; chat?: ChatSpan; file?: string };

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

/* rewind lane's hidden-turn flag filters here */
export function shownTurns(
  turns: readonly TurnSummary[],
  hiddenRuns: ReadonlySet<string> = new Set(),
): readonly TurnSummary[] {
  return turns.filter((turn) => !hiddenRuns.has(turn.run_id));
}

export function visibleScope(scope: DiffScope, turns: readonly TurnSummary[]): DiffScope {
  if (turns.length === 0) {
    return ALL_SCOPE;
  }

  if (scope.kind !== "turn") {
    return scope;
  }

  const start = turns.some((turn) => turn.run_id === scope.runId);
  const through = scope.through;
  const end = through.kind !== "run" || turns.some((turn) => turn.run_id === through.runId);

  return start && end ? scope : { kind: "latest" };
}

const NO_START: readonly TurnState[] = ["not_saved", "dropped"];
const HAS_END: readonly TurnState[] = ["ready", "stand_in"];

/* running reads to now; idle uses stored tree */
export function chatSpan(
  turns: readonly TurnSummary[],
): { kind: "turn"; turn: TurnSummary; until: TurnUntil; chat: ChatSpan } | null {
  const first = turns.find((turn) => !NO_START.includes(turn.state));
  const newest = turns.at(-1);

  if (first === undefined || newest === undefined) {
    return null;
  }

  if (!HAS_END.includes(newest.state)) {
    return { kind: "turn", turn: first, until: { kind: "now" }, chat: { endsAt: null } };
  }

  const until: TurnUntil =
    newest.run_id === first.run_id ? { kind: "end" } : { kind: "run", run_id: newest.run_id };

  return { kind: "turn", turn: first, until, chat: { endsAt: newest.number } };
}

export function resolveScope(scope: DiffScope, turns: readonly TurnSummary[]): ResolvedScope {
  if (scope.kind === "all") {
    return scope;
  }

  if (scope.kind === "chat") {
    return chatSpan(turns) ?? { kind: "none" };
  }

  const turn =
    scope.kind === "latest" ? turns.at(-1) : turns.find((found) => found.run_id === scope.runId);

  if (turn === undefined) {
    return { kind: "none" };
  }

  const through: Through = scope.kind === "latest" ? { kind: "same" } : scope.through;

  const file = scope.kind === "turn" ? scope.file : undefined;

  return {
    kind: "turn",
    turn,
    until: untilOf(turn, through),
    ...(file === undefined ? {} : { file }),
  };
}

export function latestLabel(turns: readonly TurnSummary[]): string {
  return turns.at(-1)?.state === "running" ? "So far" : "Latest turn";
}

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

  if (value === "latest" || value === "chat") {
    return { kind: value };
  }

  return ALL_SCOPE;
}

export function parseThrough(value: string): Through {
  if (value.startsWith(RUN_PREFIX)) {
    return { kind: "run", runId: value.slice(RUN_PREFIX.length) };
  }

  return value === "now" ? { kind: "now" } : { kind: "same" };
}
