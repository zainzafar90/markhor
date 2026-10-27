import { openDetailsAround } from "../markdown/rich-details-open.ts";
import { appendAll } from "./find-append.ts";
import { matchSpans } from "./find-match.ts";

const ALL = "zenro-find";
const CURRENT = "zenro-find-current";
/* chrome inside a searchable root */
const SKIPPED = "button, [aria-hidden='true'], [data-find-skip]";
export const BLOCKS =
  "p, li, pre, td, th, tr, h1, h2, h3, h4, h5, h6, blockquote, div, dt, dd, table";
/* centred when the match is this close */
const CENTRED_PX = 4;

export type PaintTarget = { blockId: string; k: number };

type Placed = { nodes: Text[]; starts: number[]; text: string };

function registry(): HighlightRegistry | null {
  return typeof CSS !== "undefined" && "highlights" in CSS ? CSS.highlights : null;
}

/* only block changes separate; inline spans join */
function place(root: Element): Placed {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode: (node) =>
      node.parentElement?.closest(SKIPPED) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT,
  });
  const placed: Placed = { nodes: [], starts: [], text: "" };
  let lastBlock: Element | null = null;

  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node instanceof Text) {
      const block = node.parentElement?.closest(BLOCKS) ?? null;

      if (block !== lastBlock && placed.text !== "") {
        placed.text += "\n";
      }

      lastBlock = block;
      placed.nodes.push(node);
      placed.starts.push(placed.text.length);
      placed.text += node.data;
    }
  }

  return placed;
}

function locate(placed: Placed, offset: number): [Text, number] | null {
  let low = 0;
  let high = placed.nodes.length - 1;

  while (low < high) {
    const middle = (low + high + 1) >> 1;

    if ((placed.starts[middle] ?? 0) <= offset) {
      low = middle;
    } else {
      high = middle - 1;
    }
  }

  const node = placed.nodes[low];
  const start = placed.starts[low];

  return node === undefined || start === undefined
    ? null
    : [node, Math.min(offset - start, node.length)];
}

function rowRanges(row: Element, pattern: RegExp): Range[] {
  const ranges: Range[] = [];

  for (const root of row.querySelectorAll("[data-find-text]")) {
    const placed = place(root);

    for (const span of matchSpans(placed.text, pattern)) {
      const start = locate(placed, span.start);
      const end = locate(placed, span.end);

      if (start !== null && end !== null) {
        const range = document.createRange();

        range.setStart(...start);
        range.setEnd(...end);
        ranges.push(range);
      }
    }
  }

  return ranges;
}

/* the top row's matches already scrolled past */
export function matchesAbove(row: Element, pattern: RegExp | null, top: number): number {
  if (pattern === null) {
    return 0;
  }

  return rowRanges(row, pattern).filter((range) => range.getBoundingClientRect().bottom <= top)
    .length;
}

export function clearMatches(): void {
  registry()?.delete(ALL);
  registry()?.delete(CURRENT);
}

/* a row's ranges until its DOM changes */
export type RowCache = WeakMap<Element, { pattern: RegExp; ranges: readonly Range[] }>;

/* paints mounted rows only; returns the current range */
export function paintMatches(
  canvas: Element,
  pattern: RegExp | null,
  target: PaintTarget | null,
  cache: RowCache,
): Range | null {
  if (pattern === null) {
    clearMatches();
    return null;
  }

  const all: Range[] = [];
  let current: Range | null = null;

  for (const row of canvas.querySelectorAll<HTMLElement>(".transcript-row")) {
    const cached = cache.get(row);
    const found = cached?.pattern === pattern ? cached.ranges : rowRanges(row, pattern);
    const ranges = [...found];

    cache.set(row, { pattern, ranges: found });

    if (target !== null && row.dataset["blockId"] === target.blockId && ranges.length > 0) {
      current = ranges.splice(Math.min(target.k, ranges.length - 1), 1)[0] ?? null;
    }

    appendAll(all, ranges);
  }

  /* closed details hides the hit until opened */
  openDetailsAround(current?.startContainer.parentElement ?? null);

  const highlights = registry();

  if (highlights !== null && typeof Highlight === "function") {
    const everything = new Highlight();

    for (const range of all) {
      everything.add(range);
    }

    highlights.set(ALL, everything);
    highlights.set(CURRENT, current ? new Highlight(current) : new Highlight());
  }

  return current ?? null;
}

/* null once the range sits mid-viewport */
export function centreOffset(range: Range, viewport: Element): number | null {
  const match = range.getBoundingClientRect();
  const view = viewport.getBoundingClientRect();
  const delta = (match.top + match.bottom) / 2 - (view.top + view.bottom) / 2;

  return Math.abs(delta) <= CENTRED_PX ? null : delta;
}
