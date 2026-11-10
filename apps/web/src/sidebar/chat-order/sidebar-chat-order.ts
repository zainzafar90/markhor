import type { SidebarItem } from "../../conversations/sidebar-items.ts";
import { reorderKeys, type DropPlace, type RowCompare } from "../sidebar-sort.ts";

export const CHAT_ORDER_KEY = "markhor.sidebar.chat-order";
const MAX_IDS = 500;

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

/* unloaded ids keep their place */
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

  return [...next, ...others].slice(0, MAX_IDS);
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
