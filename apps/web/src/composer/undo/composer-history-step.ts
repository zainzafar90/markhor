import {
  isRedoKey,
  isUndoKey,
  popFor,
  popRedoFor,
  pushEntry,
  pushRedo,
  type UndoEntry,
} from "./composer-undo.ts";

export type HistoryStep = {
  undo: UndoEntry[];
  redo: UndoEntry[];
  text: string;
  caret: number | undefined;
};

type Keys = Parameters<typeof isUndoKey>[0];

/* null: key is the browser's */
export function historyStep(
  stacks: { undo: UndoEntry[]; redo: UndoEntry[] },
  current: string,
  event: Keys,
  platform: string,
): HistoryStep | null {
  if (isRedoKey(event, platform)) {
    const next = popRedoFor(stacks.redo, current);

    return (
      next && {
        undo: pushEntry(stacks.undo, next.entry),
        redo: next.stack,
        text: next.entry.after,
        caret: undefined,
      }
    );
  }

  const popped = isUndoKey(event) ? popFor(stacks.undo, current) : null;

  return (
    popped && {
      undo: popped.stack,
      redo: pushRedo(stacks.redo, popped.entry),
      text: popped.entry.before,
      caret: popped.entry.caret,
    }
  );
}
