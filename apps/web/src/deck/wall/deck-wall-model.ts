import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatStatus } from "../../status/chat-status.ts";
import { changeLine } from "../away/away-summary-model.ts";
import { DEFAULT_DECK_CAP } from "../state/deck-model.ts";
import type { PeekData } from "../peek/deck-peek-queries.ts";
import type { DeckKey } from "../state/deck-key-model.ts";

export const WALL_COLUMNS = 3;

export type WallKey = "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown";

const STEP: Record<WallKey, number> = {
  ArrowLeft: -1,
  ArrowRight: 1,
  ArrowUp: -WALL_COLUMNS,
  ArrowDown: WALL_COLUMNS,
};

export function isWallKey(key: string): key is WallKey {
  return key in STEP;
}

export function wallAction(
  event: DeckKey,
  scope: { tile: boolean; typing: boolean },
): WallKey | "reply" | "open" | "close" | null {
  if (event.defaultPrevented || event.isComposing) {
    return null;
  }

  if (event.key === "Escape") {
    return "close";
  }

  const mod = event.metaKey || event.ctrlKey;

  if (mod && event.key.toLowerCase() === "o") {
    return "open";
  }

  if (scope.typing || mod || event.altKey) {
    return null;
  }

  if (isWallKey(event.key)) {
    return event.key;
  }

  return event.key === "Enter" && scope.tile ? "reply" : null;
}

export type WallSelection = { key: string | null; order: readonly string[] };

export function selectWall(order: readonly string[], previous: WallSelection): WallSelection {
  if (
    order.length === previous.order.length &&
    order.every((key, at) => key === previous.order[at])
  ) {
    return previous;
  }

  if (previous.key !== null && order.includes(previous.key)) {
    return { key: previous.key, order };
  }

  const at = previous.order.indexOf(previous.key ?? "");

  for (let distance = 1; distance < previous.order.length; distance += 1) {
    const neighbours = [previous.order[at + distance], previous.order[at - distance]];
    const survivor = neighbours.find((key) => key !== undefined && order.includes(key));

    if (survivor !== undefined) {
      return { key: survivor, order };
    }
  }

  return { key: order[0] ?? null, order };
}

/* a move onto an empty slot or off the grid stays put */
export function moveWall(index: number, key: WallKey, cards: number): number {
  const next = index + STEP[key];
  const sideways = key === "ArrowLeft" || key === "ArrowRight";

  if (next < 0 || next >= cards) {
    return index;
  }

  const sameRow = Math.floor(next / WALL_COLUMNS) === Math.floor(index / WALL_COLUMNS);

  return sideways && !sameRow ? index : next;
}

/* whole rows, at least the Deck cap */
export function wallSlots(cards: number, cap: number = DEFAULT_DECK_CAP): number {
  const wanted = Math.max(cards, cap);

  return Math.ceil(wanted / WALL_COLUMNS) * WALL_COLUMNS;
}

/* "6 chats · 1 need you · 1 failed" */
export function wallCounts(cards: readonly ChatRow[]): string {
  const statuses = cards.map(chatStatus);
  const need = statuses.filter((status) => status === "needs_you").length;
  const failed = statuses.filter((status) => status === "failed").length;
  const noun = cards.length === 1 ? "chat" : "chats";

  return `${cards.length} ${noun} · ${need} ${need === 1 ? "needs" : "need"} you · ${failed} failed`;
}

export function wallAgentLine(data: PeekData | undefined, error: Error | null): string {
  if (data === undefined) {
    return error === null ? "Reading the chat…" : "Couldn't read this chat.";
  }

  return changeLine(data.exchange.agent) ?? "No words from the agent yet.";
}
