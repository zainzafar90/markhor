export type UndoEntry = { before: string; caret: number; after: string };

const LIMIT = 50;

/* one undo step per programmatic edit */
export function pushEntry(stack: UndoEntry[], entry: UndoEntry): UndoEntry[] {
  const top = stack[stack.length - 1];

  if (entry.before === entry.after || entry.after === "") {
    return stack;
  }

  if (top && top.before === entry.before && top.after === entry.after) {
    return stack;
  }

  return [...stack, entry].slice(-LIMIT);
}

/* only while text matches that edit */
export function popFor(
  stack: UndoEntry[],
  current: string,
): { stack: UndoEntry[]; entry: UndoEntry } | null {
  const entry = stack[stack.length - 1];

  if (!entry || entry.after !== current) {
    return null;
  }

  return { stack: stack.slice(0, -1), entry };
}

export function isUndoKey(event: {
  key: string;
  metaKey: boolean;
  ctrlKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
}): boolean {
  return (
    event.key.toLowerCase() === "z" &&
    (event.metaKey || event.ctrlKey) &&
    !event.shiftKey &&
    !event.altKey
  );
}
