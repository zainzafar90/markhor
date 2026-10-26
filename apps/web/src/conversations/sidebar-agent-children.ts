import type { SidebarItem } from "./sidebar-items.ts";

type RowItem = Extract<SidebarItem, { kind: "row" }>;

function chatKey(envKey: string, conversationId: string): string {
  return `${envKey}\n${conversationId}`;
}

function parentKey(item: RowItem): string | null {
  const { startedBy } = item.row;

  return startedBy === undefined ? null : chatKey(item.row.envKey, startedBy);
}

function titleIndex(items: readonly SidebarItem[]): Map<string, string> {
  return new Map(
    items.flatMap((item): [string, string][] =>
      item.kind === "row" ? [[chatKey(item.row.envKey, item.row.id), item.row.title]] : [],
    ),
  );
}

function withHint(items: readonly SidebarItem[]): SidebarItem[] {
  const titles = titleIndex(items);

  return items.map((item): SidebarItem => {
    const key = item.kind === "row" ? parentKey(item) : null;

    if (item.kind !== "row" || key === null) {
      return item;
    }

    return { ...item, agentChild: { parentTitle: titles.get(key) ?? null, under: false } };
  });
}

export function agentChildHint(parentTitle: string | null): string {
  return parentTitle === null ? "started by an agent" : `started by ${parentTitle}`;
}

/* only chats a person started can be parents */
function nestRun(run: readonly RowItem[]): RowItem[] {
  const roots = new Set(
    run
      .filter((item) => item.row.startedBy === undefined)
      .map((item) => chatKey(item.row.envKey, item.row.id)),
  );
  const underParent = (item: RowItem): boolean => {
    const key = parentKey(item);

    return key !== null && roots.has(key);
  };
  const children = run.filter(underParent);

  return run
    .filter((item) => !underParent(item))
    .flatMap((item) => [
      item,
      ...children
        .filter((child) => parentKey(child) === chatKey(item.row.envKey, item.row.id))
        .map((child): RowItem => ({
          ...child,
          agentChild: { parentTitle: child.agentChild?.parentTitle ?? null, under: true },
        })),
    ]);
}

function isNestable(item: SidebarItem): item is RowItem {
  return item.kind === "row" && item.inGroup !== true;
}

/* a run is rows with no heading or fold between them */
export function nestAgentChats(items: readonly SidebarItem[]): SidebarItem[] {
  const out: SidebarItem[] = [];
  let run: RowItem[] = [];

  function flush(): void {
    out.push(...nestRun(run));
    run = [];
  }

  for (const item of withHint(items)) {
    if (isNestable(item)) {
      run.push(item);
    } else {
      flush();
      out.push(item);
    }
  }

  flush();

  return out;
}
