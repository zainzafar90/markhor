import type { SidebarItem } from "../../conversations/sidebar-items.ts";
import { reorderKeys, type DropPlace, type RowCompare } from "../sidebar-sort.ts";

export const CHAT_ORDER_KEY = "markhor.sidebar.chat-order";
export const MAX_CHAT_ORDER = 5000;

/* ranked chats lead; pending chats stay first */
export function withChatOrder(base: RowCompare, saved: readonly string[]): RowCompare {
  if (saved.length === 0) {
    return base;
  }

  const rank = new Map(saved.map((id, index) => [id, index]));

  return (left, right) => {
    const a = rank.get(left.id);
    const b = rank.get(right.id);

    if (!left.known || !right.known || (a === undefined && b === undefined)) {
      return base(left, right);
    }

    if (a === undefined || b === undefined) {
      return a === undefined ? 1 : -1;
    }

    return a - b;
  };
}

export function parseChatOrder(raw: string | null): readonly string[] {
  if (raw === null) {
    return [];
  }

  try {
    const parsed: unknown = JSON.parse(raw);

    if (Array.isArray(parsed) && parsed.every((id) => typeof id === "string")) {
      return parsed;
    }

    console.warn("markhor: saved chat order is not a list of ids");
  } catch (error) {
    console.warn("markhor: saved chat order unreadable", error);
  }

  return [];
}

/* over the bound, oldest unloaded ids drop */
export function moveChatOrder(
  saved: readonly string[],
  run: readonly string[],
  moved: string,
  target: string,
  place: DropPlace,
  live: ReadonlySet<string>,
): string[] {
  const next = reorderKeys(run, moved, target, place);
  const inRun = new Set(next);
  const others = saved.filter((id) => !inRun.has(id));
  let spare = next.length + others.length - MAX_CHAT_ORDER;
  const kept: string[] = [];

  for (const id of others.toReversed()) {
    if (spare > 0 && !live.has(id)) {
      spare -= 1;
    } else {
      kept.unshift(id);
    }
  }

  return [...next, ...kept];
}

/* chats the server ranked, in rank order */
export function rankedIds(
  chats: readonly { conversation_id: string; marks: { order?: number } }[],
): string[] {
  return chats
    .flatMap((chat) =>
      chat.marks.order === undefined ? [] : [{ id: chat.conversation_id, order: chat.marks.order }],
    )
    .toSorted((left, right) => left.order - right.order)
    .map((chat) => chat.id);
}

export type ChatNeighbours = { up: string | null; down: string | null };

/* consecutive known rows, no heading between */
export function chatRuns(items: readonly SidebarItem[]): string[][] {
  const runs: string[][] = [];
  let open: string[] | null = null;

  for (const item of items) {
    if (item.kind !== "row") {
      open = null;
    } else if (item.row.known && !item.agentChild?.under && !item.inGroup) {
      if (open === null) {
        open = [];
        runs.push(open);
      }

      open.push(item.row.id);
    }
  }

  return runs;
}

export function neighbourMap(runs: readonly string[][]): Map<string, ChatNeighbours> {
  const map = new Map<string, ChatNeighbours>();

  for (const run of runs) {
    run.forEach((id, at) => map.set(id, { up: run[at - 1] ?? null, down: run[at + 1] ?? null }));
  }

  return map;
}
