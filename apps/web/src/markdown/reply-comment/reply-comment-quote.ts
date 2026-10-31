import { BLOCKS } from "../../find/find-paint.ts";
import { clipQuote } from "../../reply-comments/reply-comment-format.ts";

export type QuoteNode = {
  nodeType: number;
  textContent: string | null;
  childNodes: Iterable<QuoteNode>;
  tagName?: string;
  parentNode?: QuoteNode | null;
  matches?(selector: string): boolean;
  getAttribute?(name: string): string | null;
};

/* file links quote; controls and headers do not */
const CHROME = ".md-code-head, button:not(.file-link), [aria-hidden='true'], [data-find-skip]";

function breakLine(out: string[]): void {
  const last = out.at(-1);

  if (last !== undefined && !last.endsWith("\n")) {
    out.push("\n");
  }
}

function collect(node: QuoteNode, out: string[]): void {
  if (node.nodeType === 3) {
    out.push(node.textContent ?? "");
    return;
  }

  if (node.nodeType === 1 && node.matches?.(CHROME)) {
    return;
  }

  if (node.tagName === "BR") {
    out.push("\n");
    return;
  }

  const source = node.getAttribute?.("data-reply-source") ?? null;
  const block = node.tagName === "FIGURE" || (node.matches?.(BLOCKS) ?? false);

  if (block) {
    breakLine(out);
  }

  if (source !== null) {
    out.push(source);
  } else {
    for (const child of node.childNodes) {
      collect(child, out);
    }
  }

  if (block) {
    breakLine(out);
  }
}

/* quote source, excluding controls and hidden chrome */
export function quoteFromRange(range: {
  commonAncestorContainer?: QuoteNode;
  cloneContents(): QuoteNode;
}): string {
  for (let node = range.commonAncestorContainer; node; node = node.parentNode ?? undefined) {
    const source = node.getAttribute?.("data-reply-source");

    if (source !== undefined && source !== null) {
      return clipQuote(source);
    }
  }

  const out: string[] = [];

  collect(range.cloneContents(), out);

  return clipQuote(out.join(""));
}
