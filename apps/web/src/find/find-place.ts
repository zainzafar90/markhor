import type { MatchSpan } from "./find-match.ts";

/* chrome inside a searchable root */
const SKIPPED = "button, [aria-hidden='true'], [data-find-skip]";
export const BLOCKS =
  "p, li, pre, td, th, tr, h1, h2, h3, h4, h5, h6, blockquote, div, dt, dd, table";

export type Segment = { start: number; end: number };

export type Placed = {
  nodes: Text[];
  starts: number[];
  text: string;
  segments: Segment[];
  matches?: { source: string; spans: MatchSpan[] | null };
  whole?: { source: string; ranges: (StaticRange | null)[] };
};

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

export function locate(placed: Placed, offset: number): [Text, number] | null {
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

/* highlight-only: unlike a Range, no DOM mutation tracking */
export function spanStatic(placed: Placed, startAt: number, endAt: number): StaticRange | null {
  const start = locate(placed, startAt);
  const end = locate(placed, endAt);

  if (start === null || end === null) {
    return null;
  }

  return new StaticRange({
    startContainer: start[0],
    startOffset: start[1],
    endContainer: end[0],
    endOffset: end[1],
  });
}

export function liveRange(span: StaticRange): Range {
  const range = document.createRange();

  range.setStart(span.startContainer, span.startOffset);
  range.setEnd(span.endContainer, span.endOffset);

  return range;
}
