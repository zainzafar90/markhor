import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import {
  currentShelveRule,
  holdsOnDeck,
  shelvesWhenQuiet,
  type ShelveRule,
} from "../../sidebar/shelve/shelve-rule.ts";
import { chatStatus } from "../../status/chat-status.ts";

export const DEFAULT_DECK_CAP = 6;
/* full: shelved only for lack of room */
export type Deck = { cards: ChatRow[]; shelf: ChatRow[]; full: ChatRow[] };

export function slotKey(row: Pick<ChatRow, "envKey" | "id">): string {
  return `${row.envKey}:${row.id}`;
}

function timeOf(row: ChatRow): number {
  return row.lastActivityAt === null
    ? Number.MAX_SAFE_INTEGER
    : Date.parse(row.lastActivityAt) || 0;
}

function newestFirst(left: ChatRow, right: ChatRow): number {
  return timeOf(right) - timeOf(left);
}

function returnDue(row: ChatRow, now: number): boolean {
  return row.returnAt != null && Date.parse(row.returnAt) <= now;
}

function isLive(row: ChatRow, now: number, rule: ShelveRule): boolean {
  if (!row.known || row.snoozed) {
    return false;
  }

  if (returnDue(row, now)) {
    return true;
  }

  /* helpers hide under parent until they need you */
  if (row.startedBy !== undefined && row.attention === null) {
    return false;
  }

  return !shelvesWhenQuiet(row, now, rule);
}

/* lower leaves first when the deck is full */
function keepRank(row: ChatRow, now: number, rule: ShelveRule): number {
  if (holdsOnDeck(row, rule)) {
    return 4;
  }

  const status = chatStatus(row);

  if (status === "needs_you") {
    return 3;
  }

  if (row.unread || returnDue(row, now)) {
    return 2;
  }

  return status === "idle" ? 0 : 1;
}

function leavesFirst(left: ChatRow, right: ChatRow, now: number, rule: ShelveRule): number {
  return keepRank(left, now, rule) - keepRank(right, now, rule) || timeOf(left) - timeOf(right);
}

/* the oldest read card makes room first */
function makeRoom(live: readonly ChatRow[], cap: number, now: number, rule: ShelveRule): ChatRow[] {
  const extra = live.length - cap;

  if (extra <= 0) {
    return [...live];
  }

  const leaving = new Set(
    live.toSorted((left, right) => leavesFirst(left, right, now, rule)).slice(0, extra),
  );

  return live.filter((row) => !leaving.has(row));
}

function bySlots(slots: readonly string[]): (left: ChatRow, right: ChatRow) => number {
  const position = (row: ChatRow): number => {
    const index = slots.indexOf(slotKey(row));

    return index === -1 ? Number.MAX_SAFE_INTEGER : index;
  };

  return (left, right) => position(left) - position(right) || newestFirst(left, right);
}

export function buildDeck(
  rows: readonly ChatRow[],
  slots: readonly string[],
  now: number,
  cap: number = DEFAULT_DECK_CAP,
  rule: ShelveRule = currentShelveRule(),
): Deck {
  const live = rows.filter((row) => isLive(row, now, rule));
  const kept = new Set(makeRoom(live, cap, now, rule));
  const shelf = rows.filter((row) => row.known && !kept.has(row)).toSorted(newestFirst);

  return {
    cards: rows.filter((row) => kept.has(row)).toSorted(bySlots(slots)),
    shelf,
    full: shelf.filter((row) => live.includes(row)),
  };
}
