import type { TodoItem, TodoListReply } from "../contract/run/todo-contract.ts";

/* longer lists fold around the current item */
const FOLD_ABOVE = 6;
const FOCUS_WINDOW = 3;

/* desktop shows a plan this long in full */
export const DESKTOP_FOLD_ABOVE = 7;

export type TodoSummary = {
  total: number;
  done: number;
  /* first in progress, else first not done */
  current: number | null;
  finished: boolean;
};

export type FoldSide = "earlier" | "later";

export type TodoRow =
  | { kind: "item"; index: number; item: TodoItem }
  | { kind: "fold"; side: FoldSide; count: number };

export type OpenFolds = Readonly<Record<FoldSide, boolean>>;

export function todoSummary(items: readonly TodoItem[]): TodoSummary {
  const done = items.filter((item) => item.status === "completed").length;
  const active = items.findIndex((item) => item.status === "in_progress");
  const next = items.findIndex((item) => item.status !== "completed");
  const current = active >= 0 ? active : next;

  return {
    total: items.length,
    done,
    current: current >= 0 ? current : null,
    finished: items.length > 0 && done === items.length,
  };
}

function itemRows(items: readonly TodoItem[], from: number, to: number): TodoRow[] {
  return items
    .slice(from, to)
    .map((item, offset) => ({ kind: "item", index: from + offset, item }));
}

/* window of three, fold rows for the rest */
export function todoRows(
  items: readonly TodoItem[],
  summary: TodoSummary,
  open: OpenFolds,
  foldAbove = FOLD_ABOVE,
): TodoRow[] {
  const total = items.length;

  if (total <= foldAbove) {
    return itemRows(items, 0, total);
  }

  const focus = summary.current ?? total - 1;
  const start = Math.min(Math.max(focus - 1, 0), total - FOCUS_WINDOW);
  const end = start + FOCUS_WINDOW;
  const earlier: TodoRow[] = open.earlier
    ? itemRows(items, 0, start)
    : [{ kind: "fold", side: "earlier", count: start }];
  const later: TodoRow[] = open.later
    ? itemRows(items, end, total)
    : [{ kind: "fold", side: "later", count: total - end }];

  return [
    ...(start > 0 ? earlier : []),
    ...itemRows(items, start, end),
    ...(end < total ? later : []),
  ];
}

/* a different list ends a dismissal */
export function todoSignature(items: readonly TodoItem[]): string {
  return JSON.stringify(items.map((item) => [item.text, item.status]));
}

export function todoLabel(items: readonly TodoItem[], summary: TodoSummary): string {
  const counted = `${summary.done} of ${summary.total} complete.`;
  const current = summary.current === null ? null : items[summary.current];

  return current ? `${counted} Current: ${current.text}` : counted;
}

/* offline: the list may lag the agent */
export function staleLabel(label: string, offlineReason: string | null): string {
  return offlineReason === null ? label : `${label} Offline, may be out of date.`;
}

/* segment strips only fit short lists */
export const MAX_SEGMENTS = 10;

/* an event landed during GET may be newer */
export function newerTodos(
  current: TodoListReply | undefined,
  fetched: TodoListReply,
): TodoListReply {
  return current !== undefined && current.seq > fetched.seq ? current : fetched;
}

/* a failed refetch keeps cached items */
export function todoFailed(query: { isError: boolean; data: unknown }): boolean {
  return query.isError && query.data === undefined;
}
