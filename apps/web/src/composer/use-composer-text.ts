import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";

import type { ComposerText } from "./text/composer-text-contract.ts";
import { readDraft, writeDraft } from "./composer-draft.ts";
import { registerInserter, registerUpdater, withSnippet } from "./composer-insert.ts";
import { historyStep } from "./undo/composer-history-step.ts";
import { pushTyped } from "./undo/composer-typing.ts";
import { clearedHistory, pushEntry, type UndoEntry } from "./undo/composer-undo.ts";
import { findTrigger } from "./trigger/composer-trigger.ts";
import { isDismissed, type DismissedTrigger } from "./trigger/composer-dismissal.ts";

export type { ComposerText };

/* text, caret and the menu trigger they make */
export function useComposerText(conversationId: string): ComposerText {
  const input = useRef<HTMLTextAreaElement>(null);
  const [text, setText] = useState(() => readDraft(conversationId));
  const [caret, setCaret] = useState(text.length);
  const [composing, setComposing] = useState(false);
  /* the trigger's own char: gone means not dismissed */
  const [dismissed, setDismissed] = useState<DismissedTrigger | null>(null);
  const placeCaret = useRef<number | null>(null);
  const current = useRef(text);
  const undo = useRef<UndoEntry[]>([]);
  const redo = useRef<UndoEntry[]>([]);
  /* latest set(), for long-lived registrations */
  const apply = useRef<(next: string) => void>(() => undefined);
  const revision = useRef(0);
  const [focused, setFocused] = useState(false);
  const found = useMemo(
    () => (focused ? findTrigger(text, caret, composing) : null),
    [focused, text, caret, composing],
  );

  if (
    dismissed !== null &&
    (text[dismissed.start] !== dismissed.char || (found !== null && !isDismissed(found, dismissed)))
  ) {
    setDismissed(null);
  }

  /* each render: set() may have moved it */
  useLayoutEffect(() => {
    const at = placeCaret.current;

    current.current = text;
    apply.current = (next) => set(next);

    if (at !== null && input.current) {
      placeCaret.current = null;
      input.current.setSelectionRange(at, at);
    }
  });

  useEffect(
    () =>
      registerInserter(conversationId, (snippet) => {
        apply.current(withSnippet(current.current, snippet));
        /* after a closing dialog restores focus */
        requestAnimationFrame(() => input.current?.focus());
      }),
    [conversationId],
  );

  useEffect(
    () => registerUpdater(conversationId, (change) => apply.current(change(current.current))),
    [conversationId],
  );

  function show(next: string, at = next.length): void {
    revision.current += 1;
    setText(next);
    setCaret(at);
    placeCaret.current = at;
    current.current = next;
  }

  function set(next: string, at = next.length): void {
    const before = current.current;

    redo.current = [];
    undo.current = pushEntry(undo.current, {
      before,
      caret: input.current?.selectionStart ?? before.length,
      after: next,
    });
    show(next, at);
    writeDraft(conversationId, next);
  }

  function clear(): void {
    ({ undo: undo.current, redo: redo.current } = clearedHistory());
    show("");
    writeDraft(conversationId, "");
  }

  function closeMenu(next: string): void {
    const opened = findTrigger(next, next.length, false);

    setDismissed(
      opened && { start: opened.start, char: next[opened.start] ?? "", query: opened.query },
    );
  }

  return {
    input,
    text,
    read: () => current.current,
    revision: () => revision.current,
    trigger: isDismissed(found, dismissed) ? null : found,
    set,
    clear,
    restoreText(next) {
      set(next);
      closeMenu(next);
    },
    showSaved(next) {
      show(next);
      closeMenu(next);
    },
    replace(start, end, insert, keepOpen) {
      set(`${text.slice(0, start)}${insert}${text.slice(end)}`, start + insert.length);
      setDismissed(
        keepOpen
          ? null
          : {
              start,
              char: text[start] ?? "",
              query: findTrigger(insert, insert.length, false)?.query ?? "",
            },
      );
    },
    dismiss: () =>
      setDismissed(
        found && { start: found.start, char: text[found.start] ?? "", query: found.query },
      ),
    handlers: {
      onChange(event) {
        undo.current = pushTyped(
          undo.current,
          current.current,
          event.target.value,
          event.timeStamp,
          pushEntry,
        );
        revision.current += 1;
        redo.current = [];
        setText(event.target.value);
        setCaret(event.target.selectionStart);
        current.current = event.target.value;
        writeDraft(conversationId, event.target.value);
      },
      onUndoKey(event) {
        const stacks = { undo: undo.current, redo: redo.current };
        const step = historyStep(stacks, current.current, event, navigator.platform);

        if (!step) {
          return;
        }

        event.preventDefault();
        undo.current = step.undo;
        redo.current = step.redo;
        show(step.text, step.caret);
        writeDraft(conversationId, step.text);
      },
      onSelect: (event) => setCaret(event.currentTarget.selectionStart),
      onFocus: () => setFocused(true),
      onBlur: () => setFocused(false),
      onCompositionStart: () => setComposing(true),
      onCompositionEnd(event) {
        setComposing(false);
        setCaret(event.currentTarget.selectionStart);
      },
    },
  };
}
