import { layoutRect } from "./find-layout-rect.ts";
import { segmentWindows } from "./find-segment-windows.ts";
import { type MatchSpan } from "./find-match.ts";
import { paintSpans } from "./find-range-spans.ts";

/* chrome inside a searchable root */
const SKIPPED = "button, [aria-hidden='true'], [data-find-skip]";
export const BLOCKS =
  "p, li, pre, td, th, tr, h1, h2, h3, h4, h5, h6, blockquote, div, dt, dd, table";

export type Segment = { start: number; end: number };

type Placed = {
  nodes: Text[];
  starts: number[];
  text: string;
  segments: Segment[];
  matches?: { source: string; spans: MatchSpan[] | null };
};

/* a row's text until its DOM changes */
export type RowCache = WeakMap<Element, Placed[]>;

/* only block changes separate; inline spans join */
export function place(root: Element): Placed {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode: (node) =>
      node.parentElement?.closest(SKIPPED) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT,
  });
  const placed: Placed = { nodes: [], starts: [], text: "", segments: [] };
  let lastBlock: Element | null = null;

  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node instanceof Text) {
      const block = node.parentElement?.closest(BLOCKS) ?? null;

      if (block !== lastBlock && placed.text !== "") {
        placed.text += "\n";
      }

      if (block !== lastBlock || placed.segments.length === 0) {
        placed.segments.push({ start: placed.text.length, end: placed.text.length });
      }

      lastBlock = block;
      placed.nodes.push(node);
      placed.starts.push(placed.text.length);
      placed.text += node.data;

      const segment = placed.segments.at(-1);

      if (segment !== undefined) {
        segment.end = placed.text.length;
      }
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

export function spanRange(placed: Placed, startAt: number, endAt: number): Range | null {
  const start = locate(placed, startAt);
  const end = locate(placed, endAt);

  if (start === null || end === null) {
    return null;
  }

  const range = document.createRange();

  range.setStart(...start);
  range.setEnd(...end);

  return range;
}

function characterRect(placed: Placed, at: number): DOMRect | ReturnType<typeof layoutRect> {
  const rect = spanRange(placed, at, at + 1)?.getBoundingClientRect() ?? {
    top: 0,
    bottom: 0,
    left: 0,
    right: 0,
  };

  if (rect.top !== 0 || rect.bottom !== 0 || rect.left !== 0 || rect.right !== 0) {
    return rect;
  }

  const closed: DOMRect[] = [];
  let parent = locate(placed, at)?.[0].parentElement?.closest("details:not([open])");

  while (parent) {
    closed.push(parent.getBoundingClientRect());
    parent = parent.parentElement?.closest("details:not([open])");
  }

  return layoutRect(rect, closed);
}

export function rowRanges(
  row: Element,
  pattern: RegExp,
  cache: RowCache,
  view: DOMRect | null,
  target: number | null,
  requestMatches: (text: string, pattern: RegExp, ready: (spans: MatchSpan[]) => void) => void,
): { ranges: Range[]; current: Range | null } {
  const roots = cache.get(row) ?? [...row.querySelectorAll("[data-find-text]")].map(place);
  const ranges: Range[] = [];
  let current: Range | null = null;
  const cursor = { at: 0 };

  cache.set(row, roots);

  for (const placed of roots) {
    const windows =
      view === null
        ? [{ start: 0, end: placed.text.length }]
        : segmentWindows(placed.segments, (at) => characterRect(placed, at), view);

    if (placed.matches?.source !== pattern.source) {
      const matches: { source: string; spans: MatchSpan[] | null } = {
        source: pattern.source,
        spans: null,
      };

      placed.matches = matches;
      requestMatches(placed.text, pattern, (spans) => {
        matches.spans = spans;
      });
    }

    if (placed.matches.spans === null) {
      return { ranges: [], current: null };
    }

    for (const { start, end, selected } of paintSpans(
      placed.text,
      pattern,
      windows,
      target,
      cursor,
      placed.matches.spans,
    )) {
      const range = spanRange(placed, start, end);

      if (range !== null) {
        if (selected) {
          current = range;
        } else {
          ranges.push(range);
        }
      }
    }
  }

  return { ranges, current };
}
