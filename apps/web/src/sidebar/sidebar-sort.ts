import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import type { ChatSort } from "./sidebar-view-settings.ts";

export type RowCompare = (left: ChatRow, right: ChatRow) => number;

function timeOf(at: string | null): number {
  return at === null ? Number.MAX_SAFE_INTEGER : Date.parse(at) || 0;
}

/* chats being created lead every sort */
function pendingFirst(left: ChatRow, right: ChatRow): number {
  return Number(left.known) - Number(right.known);
}

const COMPARE: Record<ChatSort, RowCompare> = {
  activity: (left, right) => timeOf(right.lastActivityAt) - timeOf(left.lastActivityAt),
  /* ids are time-ordered uuid v7 */
  created: (left, right) => right.id.localeCompare(left.id),
  name: (left, right) =>
    left.title.localeCompare(right.title, undefined, { sensitivity: "base", numeric: true }) ||
    left.id.localeCompare(right.id),
};

export function rowCompare(sort: ChatSort): RowCompare {
  const compare = COMPARE[sort];

  return (left, right) => pendingFirst(left, right) || compare(left, right);
}

type Keyed = { key: string };

/* saved keys lead; the rest keep order */
export function orderByKeys<T extends Keyed>(items: readonly T[], saved: readonly string[]): T[] {
  if (saved.length === 0) {
    return [...items];
  }

  const rank = new Map(saved.map((key, index) => [key, index]));
  const known = items.filter((item) => rank.has(item.key));
  const rest = items.filter((item) => !rank.has(item.key));

  return [...known.toSorted((a, b) => (rank.get(a.key) ?? 0) - (rank.get(b.key) ?? 0)), ...rest];
}

export type DropPlace = "before" | "after";

/* unknown keys or self-drop: no change */
export function reorderKeys(
  keys: readonly string[],
  moved: string,
  target: string,
  place: DropPlace,
): string[] {
  if (moved === target || !keys.includes(moved) || !keys.includes(target)) {
    return [...keys];
  }

  const rest = keys.filter((key) => key !== moved);
  const at = rest.indexOf(target) + (place === "after" ? 1 : 0);

  return [...rest.slice(0, at), moved, ...rest.slice(at)];
}
