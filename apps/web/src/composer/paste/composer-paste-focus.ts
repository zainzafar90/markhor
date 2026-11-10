import { useEffect, useRef, type RefObject } from "react";

import { transferFiles } from "../../attachments/attachment-intake.ts";

type PasteHooks = {
  /* true: attached, nothing to insert */
  paste(data: DataTransfer | null): boolean;
  onKeyDown(event: KeyboardEvent): void;
};

const OWNS_PASTE =
  "input, textarea, select, [contenteditable], dialog, [role='dialog'], [aria-modal='true'], .xterm, [data-terminal]";

export function ownsPaste(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest(OWNS_PASTE) !== null;
}

/* nothing owns it, and the composer is free */
export function stealsPaste(target: EventTarget | null, box: HTMLTextAreaElement | null): boolean {
  return box !== null && !box.disabled && !box.readOnly && !ownsPaste(target);
}

function insertAtCaret(box: HTMLTextAreaElement, text: string): void {
  box.focus();

  if (!document.execCommand("insertText", false, text)) {
    box.setRangeText(text, box.selectionStart, box.selectionEnd, "end");
    box.dispatchEvent(new Event("input", { bubbles: true }));
  }
}

export function usePasteToFocus(
  input: RefObject<HTMLTextAreaElement | null>,
  intake: PasteHooks,
): void {
  const latest = useRef(intake);

  useEffect(() => {
    latest.current = intake;
  }, [intake]);

  useEffect(() => {
    function onPaste(event: ClipboardEvent): void {
      const box = input.current;

      if (box === null || !stealsPaste(event.target, box) || event.defaultPrevented) {
        return;
      }

      const text = event.clipboardData?.getData("text") ?? "";

      if (text === "" && transferFiles(event.clipboardData ?? null).length === 0) {
        return;
      }

      event.preventDefault();
      box.focus();

      if (!latest.current.paste(event.clipboardData)) {
        insertAtCaret(box, text);
      }
    }

    const onKeyDown = (event: KeyboardEvent): void => latest.current.onKeyDown(event);

    document.addEventListener("paste", onPaste);
    document.addEventListener("keydown", onKeyDown);

    return () => {
      document.removeEventListener("paste", onPaste);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [input]);
}
