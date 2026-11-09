import type { KeyboardEvent } from "react";

import { continueList } from "./composer-list-continue.ts";
import type { ComposerText } from "./use-composer-text.ts";

/* 229: Safari's keyCode while an IME composes */
const IME_KEY_CODE = 229;

type EnterKey = {
  key: string;
  altKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  defaultPrevented: boolean;
  keyCode: number;
  isComposing: boolean;
};

/* send, menu and IME keep Enter; only a newline key continues */
export function continuesList(event: EnterKey): boolean {
  return (
    event.key === "Enter" &&
    !event.defaultPrevented &&
    !event.isComposing &&
    event.keyCode !== IME_KEY_CODE &&
    !event.altKey &&
    !event.ctrlKey &&
    !event.metaKey
  );
}

/* run after the send handler, which prevents default */
export function listEnter(event: KeyboardEvent<HTMLTextAreaElement>, draft: ComposerText): void {
  const box = event.currentTarget;

  const key: EnterKey = {
    key: event.key,
    altKey: event.altKey,
    ctrlKey: event.ctrlKey,
    metaKey: event.metaKey,
    defaultPrevented: event.defaultPrevented,
    keyCode: event.keyCode,
    isComposing: event.nativeEvent.isComposing,
  };

  if (!continuesList(key)) {
    return;
  }

  const edit = continueList(draft.read(), box.selectionStart, box.selectionEnd);

  if (edit !== null) {
    event.preventDefault();
    draft.set(edit.text, edit.caret);
  }
}
