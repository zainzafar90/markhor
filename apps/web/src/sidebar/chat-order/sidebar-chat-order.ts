import type { SidebarItem } from "../../conversations/sidebar-items.ts";
import type { RowCompare } from "../sidebar-sort.ts";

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
