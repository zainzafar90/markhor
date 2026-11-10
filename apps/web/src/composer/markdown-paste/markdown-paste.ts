import type { ClipboardEvent } from "react";

import { LARGE_PASTE_CHARS } from "../../attachments/attachment-intake.ts";
import { fenceAtCaret } from "../code-block/fence-language.ts";
import { htmlToMarkdown } from "./html-to-markdown.ts";
import { fromDom } from "./paste-node.ts";

const MAX_HTML_CHARS = 200_000;
const PLAIN_WINDOW_MS = 1_000;

let plainUntil = 0;

/* Mod+Shift+V pastes plain text */
export function notePlainKey(
  event: Pick<KeyboardEvent, "metaKey" | "ctrlKey" | "shiftKey" | "key">,
): void {
  if ((event.metaKey || event.ctrlKey) && event.shiftKey && event.key.toLowerCase() === "v") {
    plainUntil = Date.now() + PLAIN_WINDOW_MS;
  }
}

function squash(text: string): string {
  return text.replace(/\s+/g, "");
}

/* null: leave the paste alone */
export function markdownForPaste(html: string, plain: string): string | null {
  if (
    html === "" ||
    html.length > MAX_HTML_CHARS ||
    plain.length >= LARGE_PASTE_CHARS ||
    typeof DOMParser === "undefined"
  ) {
    return null;
  }

  const doc = new DOMParser().parseFromString(html, "text/html");
  const markdown = htmlToMarkdown(fromDom(doc.body));

  /* no real markup: browser paste keeps layout */
  return markdown === "" || squash(markdown) === squash(plain) ? null : markdown;
}

export function pasteMarkdown(
  event: { clipboardData: DataTransfer | null; preventDefault(): void },
  box: HTMLTextAreaElement,
): boolean {
  const data = event.clipboardData;

  if (data === null || data.files.length > 0 || Date.now() < plainUntil) {
    return false;
  }

  if (fenceAtCaret(box.value, box.selectionStart) !== null) {
    return false;
  }

  const markdown = markdownForPaste(data.getData("text/html"), data.getData("text/plain"));

  if (markdown === null) {
    return false;
  }

  event.preventDefault();

  if (!document.execCommand("insertText", false, markdown)) {
    box.setRangeText(markdown, box.selectionStart, box.selectionEnd, "end");
    box.dispatchEvent(new Event("input", { bubbles: true }));
  }

  return true;
}

export function pasteOrFallback(
  event: ClipboardEvent<HTMLTextAreaElement>,
  fallback: (event: ClipboardEvent<HTMLTextAreaElement>) => void,
): void {
  if (!pasteMarkdown(event, event.currentTarget)) {
    fallback(event);
  }
}
