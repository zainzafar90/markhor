import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { chatStatus, type ChatStatus } from "../status/chat-status.ts";

const ORDER: readonly ChatStatus[] = ["needs_you", "failed", "done"];

function waitingSince(row: ChatRow): number {
  return row.lastActivityAt === null ? 0 : Date.parse(row.lastActivityAt) || 0;
}

/* needs you (oldest wait first), then failed, then done and unread */
export function nextUp(rows: readonly ChatRow[], openId: string | null): ChatRow | null {
  const waiting = rows.filter((row) => row.known && !row.snoozed && row.id !== openId);

  for (const wanted of ORDER) {
    const match = waiting
      .filter((row) => chatStatus(row) === wanted)
      .toSorted((left, right) => waitingSince(left) - waitingSince(right))[0];

    if (match !== undefined) {
      return match;
    }
  }

  return null;
}
