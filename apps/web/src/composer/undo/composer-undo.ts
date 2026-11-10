export type TypingMark = { kind: "insert" | "delete"; end: number; at: number };

export type UndoEntry = { before: string; caret: number; after: string; typing?: TypingMark };

const LIMIT = 50;

/* one undo step per programmatic edit */
export function pushEntry(stack: UndoEntry[], entry: UndoEntry): UndoEntry[] {
  const top = stack[stack.length - 1];

  if (entry.before === entry.after) {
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

/* only while text matches the undone state */
export function popRedoFor(
  stack: UndoEntry[],
  current: string,
): { stack: UndoEntry[]; entry: UndoEntry } | null {
  const entry = stack[stack.length - 1];

  if (!entry || entry.before !== current) {
    return null;
  }

  return { stack: stack.slice(0, -1), entry };
}

export function pushRedo(stack: UndoEntry[], entry: UndoEntry): UndoEntry[] {
  return [...stack, entry].slice(-LIMIT);
}

type KeyEvent = Parameters<typeof isUndoKey>[0];

export function isRedoKey(event: KeyEvent, platform: string): boolean {
  const key = event.key.toLowerCase();

  if (event.altKey) {
    return false;
  }

  if (key === "z") {
    return (event.metaKey || event.ctrlKey) && event.shiftKey;
  }

  return (
    key === "y" && event.ctrlKey && !event.metaKey && !event.shiftKey && !/mac/i.test(platform)
  );
}

/* Send must not leave undo entries behind */
export function clearedHistory(): { undo: UndoEntry[]; redo: UndoEntry[] } {
  return { undo: [], redo: [] };
}
