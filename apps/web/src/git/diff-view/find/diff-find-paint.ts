import { findSpans, matchKey } from "./diff-find-match.ts";

const ALL = "diff-find";
const CURRENT = "diff-find-current";
export const MAX_MATCHES = 2000;

export type FindMatch = { range: Range; key: string };

function registry(): HighlightRegistry | null {
  return typeof CSS !== "undefined" && "highlights" in CSS ? CSS.highlights : null;
}

/* screen-reader-only prefixes are not code */
function codeNodes(line: Element): Text[] {
  const walker = document.createTreeWalker(line, NodeFilter.SHOW_TEXT);
  const nodes: Text[] = [];

  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node.parentElement?.closest(".visually-hidden") === null) {
      nodes.push(node as Text);
    }
  }

  return nodes;
}

function rangeAt(nodes: readonly Text[], start: number, end: number): Range | null {
  const range = document.createRange();
  let offset = 0;
  let started = false;

  for (const node of nodes) {
    const length = node.data.length;

    if (!started && start < offset + length) {
      range.setStart(node, start - offset);
      started = true;
    }

    if (started && end <= offset + length) {
      range.setEnd(node, end - offset);
      return range;
    }

    offset += length;
  }

  return null;
}

/* mounted, open files only */
export function collectRanges(root: Element, query: string): FindMatch[] {
  const ranges: FindMatch[] = [];

  for (const line of root.querySelectorAll(".diff-text")) {
    const nodes = codeNodes(line);
    const text = nodes.map((node) => node.data).join("");
    const file = line.closest(".diff-file")?.id ?? "";
    const { findSide = "", findLine = "" } = (line as HTMLElement).dataset;

    for (const span of findSpans(text, query)) {
      const range = rangeAt(nodes, span.start, span.end);

      if (range !== null) {
        ranges.push({ range, key: matchKey(file, findSide, findLine, span.start) });
      }
    }

    if (ranges.length >= MAX_MATCHES) {
      return ranges.slice(0, MAX_MATCHES);
    }
  }

  return ranges;
}

export function paintRanges(matches: readonly FindMatch[], current: number): void {
  const ranges = matches.map((match) => match.range);

  const highlights = registry();

  if (highlights === null || typeof Highlight !== "function") {
    return;
  }

  highlights.set(ALL, new Highlight(...ranges));
  highlights.set(CURRENT, new Highlight(...(ranges[current] ? [ranges[current]] : [])));
}

export function clearRanges(): void {
  registry()?.delete(ALL);
  registry()?.delete(CURRENT);
}
