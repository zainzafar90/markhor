import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatStatus, type ChatStatus } from "../../status/chat-status.ts";
import { slotKey } from "../state/deck-model.ts";
import { walkAway } from "../away/away-store.ts";
import type { AwayEntry } from "../away/away-changes.ts";

const ORDER: readonly ChatStatus[] = ["needs_you", "failed", "done"];

export function observeWaits(
  rows: readonly ChatRow[],
  waits: Map<string, number>,
  now: number = Date.now(),
): void {
  for (const row of rows) {
    const key = slotKey(row);

    if (chatStatus(row) !== "needs_you") {
      waits.delete(key);
      continue;
    }

    if (!waits.has(key)) {
      waits.set(key, now);
    }
  }
}

function waitingSince(row: ChatRow, waits?: ReadonlyMap<string, number>): number {
  const observed = waits?.get(slotKey(row));

  if (chatStatus(row) === "needs_you" && observed !== undefined) {
    return observed;
  }

  return row.lastActivityAt === null ? 0 : Date.parse(row.lastActivityAt) || 0;
}

/* needs you (oldest wait first), then failed, then done and unread */
export function nextUp(
  rows: readonly ChatRow[],
  openId: string | null,
  waits?: ReadonlyMap<string, number>,
): ChatRow | null {
  const waiting = rows.filter((row) => row.known && !row.snoozed && row.id !== openId);

  for (const wanted of ORDER) {
    const match = waiting
      .filter((row) => chatStatus(row) === wanted)
      .toSorted(
        (left, right) =>
          waitingSince(left, waits) - waitingSince(right, waits) ||
          waitingSince(left) - waitingSince(right),
      )[0];

    if (match !== undefined) {
      return match;
    }
  }

  return null;
}

export function nextDeckChat(
  rows: readonly ChatRow[],
  openId: string | null,
  waits?: ReadonlyMap<string, number>,
): AwayEntry | ChatRow | null {
  return walkAway(openId) ?? nextUp(rows, openId, waits);
}
