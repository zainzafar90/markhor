import { useEffect, useRef, type RefObject } from "react";

import { transferFiles } from "../attachments/attachment-intake.ts";

/* fields, dialogs and the terminal keep their own pastes */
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

/* one listener; a paste on bare page goes to the composer */
export function usePasteToFocus(
  input: RefObject<HTMLTextAreaElement | null>,
  onFiles: (files: readonly File[]) => void,
): void {
  const files = useRef(onFiles);

  useEffect(() => {
    files.current = onFiles;
  }, [onFiles]);

  useEffect(() => {
    function onPaste(event: ClipboardEvent): void {
      const box = input.current;

      if (box === null || !stealsPaste(event.target, box) || event.defaultPrevented) {
        return;
      }

      const dropped = transferFiles(event.clipboardData);
      const text = event.clipboardData?.getData("text") ?? "";

      if (dropped.length === 0 && text === "") {
        return;
      }

      event.preventDefault();
      box.focus();

      if (dropped.length > 0) {
        files.current(dropped);
      } else {
        insertAtCaret(box, text);
      }
    }

    document.addEventListener("paste", onPaste);

    return () => document.removeEventListener("paste", onPaste);
  }, [input]);
}
