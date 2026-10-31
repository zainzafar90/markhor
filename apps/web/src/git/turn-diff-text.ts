import type { HeadMove, TurnSummary } from "../contract/git/turn-diff-contract.ts";
import type { ChatSpan } from "./diff-scope.ts";

/* the folder, not the agent, is what a checkpoint sees */
export const HONEST_LABEL =
  "Changes in the folder during this turn. May include edits not made by the agent.";

export const NOW_LABEL =
  "Changes in the folder since this turn started. May include edits not made by the agent.";

/* a running turn has no end yet; an idle chat stops at a stored one */
export function chatLabel(span: ChatSpan): string {
  const base = "Changes in the folder from this chat's first turn";

  return span.endsAt === null
    ? `${base} up to now, because a turn is still running. May include edits not made by the agent.`
    : `${base} to the end of turn ${span.endsAt}. Folder edits made since are in All changes.`;
}

export const STAND_IN_LABEL = "Shows up to the next turn's start.";

const REASON_WORDS: Record<NonNullable<TurnSummary["reason"]>, string> = {
  not_git: "the folder is not a git repository",
  no_project: "the chat has no project",
  timed_out: "saving took too long",
  too_big: "too many or too large files",
  failed: "saving failed",
};

export function shortSha(sha: string): string {
  return sha.slice(0, 7);
}

export function headMovedText(move: HeadMove): string {
  return `HEAD moved ${shortSha(move.from)} → ${shortSha(move.to)} during this turn`;
}

function filesText(count: number): string {
  return `${count} ${count === 1 ? "file" : "files"}`;
}

export function changedText(turn: Pick<TurnSummary, "files" | "added" | "deleted">): string {
  return `Changed ${filesText(turn.files)} +${turn.added} −${turn.deleted}`;
}

function notSavedText(reason: TurnSummary["reason"]): string {
  const base = "Changes not saved for this turn";

  return reason === null ? base : `${base}: ${REASON_WORDS[reason]}`;
}

/* why a turn cannot open as a diff, or null when it can */
export function turnUnavailable(turn: TurnSummary): string | null {
  switch (turn.state) {
    case "dropped": {
      return "No longer kept";
    }
    case "not_saved": {
      return notSavedText(turn.reason);
    }
    case "unfinished": {
      return `${notSavedText(null)}: the turn did not finish`;
    }
    default: {
      return null;
    }
  }
}

/* the one row ending a turn; null when there is nothing to say */
export function turnRowText(turn: TurnSummary): string | null {
  if (turn.state === "running") {
    return null;
  }

  /* a folder that is not a repository is the norm there, not news */
  if (turn.state === "not_saved" && turn.reason === "not_git") {
    return null;
  }

  const unavailable = turnUnavailable(turn);

  if (turn.state === "dropped") {
    return turn.files > 0 ? `${changedText(turn)} · ${unavailable}` : unavailable;
  }

  if (unavailable !== null) {
    return unavailable;
  }

  return turn.files > 0 ? changedText(turn) : null;
}
