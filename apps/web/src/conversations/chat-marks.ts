import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type {
  ConversationMarks,
  MarkChange,
} from "../contract/conversation/conversation-marks-contract.ts";

type MarkedChat = Pick<ConversationSummary, "output_seq" | "marks">;

export type SnoozePreset = "hour" | "tomorrow" | "activity";

const HOUR_MS = 60 * 60 * 1000;
const WAKE_HOUR = 9;

export function isUnread(chat: MarkedChat): boolean {
  return chat.output_seq > chat.marks.seen_seq;
}

/* shownSeq: the journal point the transcript shows */
export function seenTarget(
  chat: MarkedChat,
  visible: boolean,
  shownSeq: number | null,
): number | null {
  const shown = shownSeq !== null && shownSeq >= chat.output_seq;

  return visible && shown && isUnread(chat) ? chat.output_seq : null;
}

/* newer output or the wake time ends it */
export function isSnoozed(marks: ConversationMarks, outputSeq: number, now: number): boolean {
  const { snooze } = marks;

  if (snooze === null || outputSeq > snooze.after_seq) {
    return false;
  }

  if (snooze.until === null) {
    return true;
  }

  const until = Date.parse(snooze.until);

  return Number.isFinite(until) && now < until;
}

/* local time; null wakes only on activity */
export function snoozeUntil(preset: SnoozePreset, now: number): string | null {
  if (preset === "activity") {
    return null;
  }

  if (preset === "hour") {
    return new Date(now + HOUR_MS).toISOString();
  }

  const wake = new Date(now);

  wake.setDate(wake.getDate() + 1);
  wake.setHours(WAKE_HOUR, 0, 0, 0);

  return wake.toISOString();
}

/* mirrors the server's rule for an instant row */
export function applyMark(
  marks: ConversationMarks,
  change: MarkChange,
  outputSeq: number,
): ConversationMarks {
  switch (change.mark) {
    case "seen": {
      return { ...marks, seen_seq: Math.max(marks.seen_seq, change.seq) };
    }
    case "pin": {
      return { ...marks, pinned: change.pinned };
    }
    case "snooze": {
      return { ...marks, snooze: { after_seq: outputSeq, until: change.until } };
    }
    case "wake": {
      return { ...marks, snooze: null };
    }
    case "auto_resume": {
      return { ...marks, auto_resume: change.auto_resume };
    }
    case "move": {
      /* the server picks the rank; its event refetches */
      return marks;
    }
  }
}
