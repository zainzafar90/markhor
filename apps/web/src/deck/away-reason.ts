import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { chatStatus } from "../status/chat-status.ts";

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

function statusReason(row: ChatRow): AwayReason | null {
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
    default: {
      return null;
    }
  }
}

function activeAfter(row: ChatRow, since: number): boolean {
  return row.lastActivityAt !== null && (Date.parse(row.lastActivityAt) || 0) > since;
}

/* backAt: when a shelf return was seen, ms */
export function reasonOf(
  row: ChatRow,
  since: number,
  backAt: number | undefined,
): AwayReason | null {
  if (!row.known) {
    return null;
  }

  const fromStatus = activeAfter(row, since) ? statusReason(row) : null;

  if (fromStatus !== null) {
    return fromStatus;
  }

  return backAt !== undefined && backAt > since ? "back" : null;
}
