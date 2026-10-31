import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatStatus } from "../../status/chat-status.ts";

/* most urgent first; the order Catch up walks */
export const AWAY_REASONS = ["asked", "failed", "finished", "reported", "back"] as const;

export type AwayReason = (typeof AWAY_REASONS)[number];

export const REASON_TAG: Record<AwayReason, string> = {
  asked: "asked you",
  failed: "failed",
  finished: "finished",
  reported: "agent reported",
  back: "back from shelf",
};

/* the summary's count line: "1 needs you, 3 finished" */
export const REASON_COUNT: Record<AwayReason, string> = {
  asked: "needs you",
  failed: "failed",
  finished: "finished",
  reported: "still working",
  back: "back from shelf",
};

/* "woke by …" on a summary row */
export const REASON_WOKE: Record<AwayReason, string> = {
  asked: "its question",
  failed: "a failure",
  finished: "finishing",
  reported: "an agent report",
  back: "its shelf return",
};

export function reasonRank(reason: AwayReason): number {
  return AWAY_REASONS.indexOf(reason);
}

function statusReason(row: ChatRow, outputBefore: number): AwayReason | null {
  switch (chatStatus(row)) {
    case "needs_you": {
      return "asked";
    }
    case "failed": {
      return "failed";
    }
    case "done": {
      return "finished";
    }
    case "working": {
      return "reported";
    }
    case "idle": {
      return (row.outputSeq ?? 0) > outputBefore ? "finished" : null;
    }
    default: {
      return null;
    }
  }
}

function activeAfter(row: ChatRow, since: number, until: number): boolean {
  const at = row.lastActivityAt === null ? 0 : Date.parse(row.lastActivityAt) || 0;

  return at > since && at <= until;
}

/* backAt: when a shelf return was seen, ms */
export function reasonOf(
  row: ChatRow,
  since: number,
  backAt: number | undefined,
  until: number = Infinity,
  outputBefore: number = 0,
): AwayReason | null {
  if (!row.known) {
    return null;
  }

  const fromStatus = activeAfter(row, since, until) ? statusReason(row, outputBefore) : null;

  if (fromStatus !== null) {
    return fromStatus;
  }

  return backAt !== undefined && backAt > since && backAt <= until ? "back" : null;
}
