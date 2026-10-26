import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ChangeEvent,
  type RefObject,
  type SyntheticEvent,
} from "react";

import { readDraft, writeDraft } from "./composer-draft.ts";
import { registerInserter, registerUpdater, withSnippet } from "./composer-insert.ts";
import { findTrigger, type ComposerTrigger } from "./trigger/composer-trigger.ts";

export type ComposerText = {
  input: RefObject<HTMLTextAreaElement | null>;
  text: string;
  /* the text now, for answers that arrive later */
  read(): string;
  /* null when closed or dismissed with Escape */
  trigger: ComposerTrigger | null;
  set(next: string, caret?: number): void;
  /* recalled or restored text opens no menu */
  restoreText(next: string): void;
  replace(start: number, end: number, insert: string, keepOpen: boolean): void;
  dismiss(): void;
  handlers: {
    onChange(event: ChangeEvent<HTMLTextAreaElement>): void;
    onSelect(event: SyntheticEvent<HTMLTextAreaElement>): void;
    /* menus show only for the focused box */
    onFocus(): void;
    onBlur(): void;
    onCompositionStart(): void;
    onCompositionEnd(event: SyntheticEvent<HTMLTextAreaElement>): void;
  };
};

/* text, caret and the menu trigger they make */
export function useComposerText(conversationId: string): ComposerText {
  const input = useRef<HTMLTextAreaElement>(null);
  const [text, setText] = useState(() => readDraft(conversationId));
  const [caret, setCaret] = useState(text.length);
  const [composing, setComposing] = useState(false);
  /* the trigger's own char: gone means not dismissed */
  const [dismissed, setDismissed] = useState<{ start: number; char: string } | null>(null);
  const placeCaret = useRef<number | null>(null);
  const current = useRef(text);
  const [focused, setFocused] = useState(false);
  const found = useMemo(
    () => (focused ? findTrigger(text, caret, composing) : null),
    [focused, text, caret, composing],
  );

  if (dismissed !== null && text[dismissed.start] !== dismissed.char) {
    setDismissed(null);
  }

  /* after each render: a set() may have moved it */
  useLayoutEffect(() => {
    const at = placeCaret.current;

    current.current = text;

    if (at !== null && input.current) {
      placeCaret.current = null;
      input.current.setSelectionRange(at, at);
    }
  });

  useEffect(
    () =>
      registerInserter(conversationId, (snippet) => {
        setText((now) => {
          const next = withSnippet(now, snippet);

          writeDraft(conversationId, next);
          placeCaret.current = next.length;
          return next;
        });
        /* after a closing dialog restores focus */
        requestAnimationFrame(() => input.current?.focus());
      }),
    [conversationId],
  );

  useEffect(
    () =>
      registerUpdater(conversationId, (change) => {
        setText((now) => {
          const next = change(now);

          writeDraft(conversationId, next);
          placeCaret.current = next.length;
          return next;
        });
      }),
    [conversationId],
  );

  function set(next: string, at = next.length): void {
    setText(next);
    setCaret(at);
    writeDraft(conversationId, next);
    placeCaret.current = at;
    current.current = next;
  }

  return {
    input,
    text,
    read: () => current.current,
    trigger: found && found.start !== dismissed?.start ? found : null,
    set,
    restoreText(next) {
      const opened = findTrigger(next, next.length, false);

      set(next);
      setDismissed(opened && { start: opened.start, char: next[opened.start] ?? "" });
    },
    replace(start, end, insert, keepOpen) {
      set(`${text.slice(0, start)}${insert}${text.slice(end)}`, start + insert.length);
      setDismissed(keepOpen ? null : { start, char: text[start] ?? "" });
    },
    dismiss: () => setDismissed(found && { start: found.start, char: text[found.start] ?? "" }),
    handlers: {
      onChange(event) {
        setText(event.target.value);
        setCaret(event.target.selectionStart);
        writeDraft(conversationId, event.target.value);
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
