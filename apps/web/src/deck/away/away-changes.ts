import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import {
  AWAY_REASONS,
  reasonOf,
  reasonRank,
  REASON_COUNT,
  type AwayReason,
} from "./away-reason.ts";
import { slotKey } from "../state/deck-model.ts";

export type AwayEntry = {
  key: string;
  id: string;
  envKey: string;
  reason: AwayReason;
  fromOrdinal?: number;
};

/* key to the time its snooze was seen lifting, ms */
export type BackTimes = ReadonlyMap<string, number>;

function activityOf(row: ChatRow): number {
  return row.lastActivityAt === null ? 0 : Date.parse(row.lastActivityAt) || 0;
}

/* Deck and Shelf chats that moved since you left, most urgent first */
export function changedChats(
  rows: readonly ChatRow[],
  since: number,
  backAt: BackTimes,
  until: number = Infinity,
  before: readonly ChatRow[] = [],
): AwayEntry[] {
  const found: Array<{ entry: AwayEntry; at: number }> = [];
  const outputBefore = new Map(before.map((row) => [slotKey(row), row.outputSeq ?? 0]));

  for (const row of rows) {
    const key = slotKey(row);
    const reason = reasonOf(row, since, backAt.get(key), until, outputBefore.get(key));

    if (reason !== null) {
      found.push({ entry: { key, id: row.id, envKey: row.envKey, reason }, at: activityOf(row) });
    }
  }

  return found
    .toSorted(
      (left, right) =>
        reasonRank(left.entry.reason) - reasonRank(right.entry.reason) || right.at - left.at,
    )
    .map((item) => item.entry);
}

export function countByReason(entries: readonly AwayEntry[], reason: AwayReason): number {
  return entries.filter((entry) => entry.reason === reason).length;
}

/* "1 needs you, 1 failed, 3 finished, 1 still working" */
export function summaryLine(entries: readonly AwayEntry[]): string {
  return AWAY_REASONS.flatMap((reason) => {
    const count = countByReason(entries, reason);

    return count === 0 ? [] : [`${count} ${REASON_COUNT[reason]}`];
  }).join(", ");
}

/* "6 chats changed. 1 needs you, 1 failed." */
export function boxLine(entries: readonly AwayEntry[]): string {
  const need = countByReason(entries, "asked");
  const failed = countByReason(entries, "failed");
  const noun = entries.length === 1 ? "chat" : "chats";
  const needs = need === 1 ? "needs" : "need";

  return `${entries.length} ${noun} changed. ${need} ${needs} you, ${failed} failed.`;
}

/* rows seen leaving the shelf keep their first sighting after `since` */
export function noteReturns(
  previouslyShelved: ReadonlySet<string>,
  rows: readonly ChatRow[],
  now: number,
  backAt: Map<string, number>,
): Set<string> {
  const shelved = new Set<string>();

  for (const row of rows) {
    const key = slotKey(row);

    if (row.snoozed) {
      shelved.add(key);
    } else if (previouslyShelved.has(key)) {
      backAt.set(key, now);
    }
  }

  return shelved;
}
