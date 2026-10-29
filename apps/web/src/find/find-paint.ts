import type { MatchSpan } from "./find-match.ts";
import { openDetailsAround } from "../markdown/rich-details-open.ts";
import { appendAll } from "./find-append.ts";
import { rowMatchesAbove } from "./find-above.ts";
import { revealCodeFences } from "./find-code-reveal.ts";
import { rowRanges, type RowCache } from "./find-ranges.ts";

export { BLOCKS } from "./find-place.ts";
export type { RowCache } from "./find-ranges.ts";

const ALL = "zenro-find";
const CURRENT = "zenro-find-current";
/* centred when the match is this close */
const CENTRED_PX = 4;

export type PaintTarget = { blockId: string; k: number };

function registry(): HighlightRegistry | null {
  return typeof CSS !== "undefined" && "highlights" in CSS ? CSS.highlights : null;
}

/* the top row's matches already scrolled past */
export function matchesAbove(row: Element, pattern: RegExp | null, top: number): number {
  if (pattern === null) {
    return 0;
  }

  return rowMatchesAbove(row, pattern, top);
}

export function clearMatches(): void {
  registry()?.delete(ALL);
  registry()?.delete(CURRENT);
}

export type Painted = { current: Range | null; windowed: boolean };

/* paints mounted rows only; windowed means a scroll must repaint */
export function paintMatches(
  canvas: Element,
  pattern: RegExp | null,
  target: PaintTarget | null,
  cache: RowCache,
  requestMatches: (text: string, pattern: RegExp, ready: (spans: MatchSpan[]) => void) => void,
): Painted {
  if (pattern === null) {
    clearMatches();
    return { current: null, windowed: false };
  }

  const all: Range[] = [];
  let current: Range | null = null;
  let windowed = false;
  const view = canvas.parentElement?.getBoundingClientRect() ?? null;

  for (const row of canvas.querySelectorAll<HTMLElement>(".transcript-row")) {
    if (target !== null && row.dataset["blockId"] === target.blockId && revealCodeFences(row)) {
      cache.delete(row);
      continue;
    }

    const selected = target !== null && row.dataset["blockId"] === target.blockId;
    const {
      ranges,
      current: picked,
      windowed: cut,
    } = rowRanges(row, pattern, cache, view, selected ? target.k : null, requestMatches);

    windowed ||= cut;

    if (picked !== null) {
      current = picked;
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

  return { current, windowed };
}

/* null once the range sits mid-viewport */
export function centreOffset(range: Range, viewport: Element): number | null {
  const match = range.getBoundingClientRect();
  const view = viewport.getBoundingClientRect();
  const delta = (match.top + match.bottom) / 2 - (view.top + view.bottom) / 2;

  return Math.abs(delta) <= CENTRED_PX ? null : delta;
}
