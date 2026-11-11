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

export type ChatNeighbours = { up: string | null; down: string | null; scope: string };

/* the server orders chats per environment and project */
export function chatScope(row: { envKey: string; projectId: string | null }): string {
  return `${row.envKey}\u0000${row.projectId ?? ""}`;
}

/* consecutive known rows, one scope */
export function chatRuns(items: readonly SidebarItem[]): string[][] {
  const runs: string[][] = [];
  let open: string[] | null = null;
  let openScope = "";

  for (const item of items) {
    if (item.kind !== "row") {
      open = null;
    } else if (item.row.known && !item.agentChild?.under && !item.inGroup) {
      const scope = chatScope(item.row);

      if (open === null || scope !== openScope) {
        open = [];
        openScope = scope;
        runs.push(open);
      }

      open.push(item.row.id);
    }
  }

  return runs;
}

export function chatScopes(items: readonly SidebarItem[]): Map<string, string> {
  const scopes = new Map<string, string>();

  for (const item of items) {
    if (item.kind === "row") {
      scopes.set(item.row.id, chatScope(item.row));
    }
  }

  return scopes;
}

export function neighbourMap(
  runs: readonly string[][],
  scopes: ReadonlyMap<string, string>,
): Map<string, ChatNeighbours> {
  const map = new Map<string, ChatNeighbours>();

  for (const run of runs) {
    run.forEach((id, at) =>
      map.set(id, {
        up: run[at - 1] ?? null,
        down: run[at + 1] ?? null,
        scope: scopes.get(id) ?? "",
      }),
    );
  }

  return map;
}
