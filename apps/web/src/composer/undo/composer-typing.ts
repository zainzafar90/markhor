import type { UndoEntry } from "./composer-undo.ts";

export const TYPING_PAUSE_MS = 1000;

type Edit = { start: number; removed: number; added: number };

export function diffEdit(before: string, after: string): Edit {
  const max = Math.min(before.length, after.length);
  let start = 0;

  while (start < max && before[start] === after[start]) {
    start += 1;
  }

  let tail = 0;

  while (
    tail < max - start &&
    before[before.length - 1 - tail] === after[after.length - 1 - tail]
  ) {
    tail += 1;
  }

  return { start, removed: before.length - start - tail, added: after.length - start - tail };
}

/* one char in or out only */
export function typingKind(edit: Edit): "insert" | "delete" | null {
  if (edit.removed === 0 && edit.added === 1) {
    return "insert";
  }

  return edit.added === 0 && edit.removed === 1 ? "delete" : null;
}

function startsWord(before: string, after: string, edit: Edit): boolean {
  const char = after[edit.start] ?? "";

  return /\s/.test(char) && edit.start > 0 && !/\s/.test(before[edit.start - 1] ?? "");
}

function continues(top: UndoEntry, edit: Edit, kind: "insert" | "delete", now: number): boolean {
  const mark = top.typing;

  if (!mark || mark.kind !== kind || now - mark.at > TYPING_PAUSE_MS) {
    return false;
  }

  /* delete: backspace or forward */
  return kind === "insert"
    ? edit.start === mark.end
    : edit.start + edit.removed === mark.end || edit.start === mark.end;
}

export function pushTyped(
  stack: UndoEntry[],
  before: string,
  after: string,
  now: number,
  push: (stack: UndoEntry[], entry: UndoEntry) => UndoEntry[],
): UndoEntry[] {
  const edit = diffEdit(before, after);
  const kind = typingKind(edit);
  const top = stack[stack.length - 1];

  if (kind === null) {
    return push(stack, { before, caret: edit.start + edit.removed, after });
  }

  const end = edit.start + edit.added;
  const mark = { kind, end, at: now };

  if (
    top &&
    top.after === before &&
    continues(top, edit, kind, now) &&
    !startsWord(before, after, edit)
  ) {
    return [...stack.slice(0, -1), { ...top, after, typing: mark }];
  }

  return push(stack, { before, caret: edit.start + edit.removed, after, typing: mark });
}
