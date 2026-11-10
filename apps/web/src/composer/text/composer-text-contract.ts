import type { ChangeEvent, KeyboardEvent, RefObject, SyntheticEvent } from "react";

import type { ComposerTrigger } from "../trigger/composer-trigger.ts";

export type ComposerText = {
  input: RefObject<HTMLTextAreaElement | null>;
  text: string;
  /* the text now, for answers that arrive later */
  read(): string;
  revision(): number;
  /* null when closed or dismissed with Escape */
  trigger: ComposerTrigger | null;
  set(next: string, caret?: number): void;
  /* after Send or stash: not undoable */
  clear(): void;
  /* recalled or restored text opens no menu */
  restoreText(next: string): void;
  /* text already persisted: shows it, writes nothing */
  showSaved(next: string): void;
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
    /* Mod+Z undoes, Mod+Shift+Z redoes */
    onUndoKey(event: KeyboardEvent<HTMLTextAreaElement>): void;
  };
};
