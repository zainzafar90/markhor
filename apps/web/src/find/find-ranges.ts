import { layoutRect } from "./find-layout-rect.ts";
import { segmentWindows } from "./find-segment-windows.ts";
import { matchSpans, type MatchSpan } from "./find-match.ts";
import { paintSpans } from "./find-range-spans.ts";
import { liveRange, locate, place, spanRange, spanStatic, type Placed } from "./find-place.ts";

/* longer text paints only what is on screen */
const WHOLE_TEXT_CHARS = 20_000;

/* a row's text until its DOM changes */
export type RowCache = WeakMap<Element, Placed[]>;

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

function wholeRanges(placed: Placed, pattern: RegExp): (StaticRange | null)[] {
  if (placed.whole?.source !== pattern.source) {
    placed.whole = {
      source: pattern.source,
      ranges: matchSpans(placed.text, pattern).map((span) =>
        spanStatic(placed, span.start, span.end),
      ),
    };
  }

  return placed.whole.ranges;
}

type RowPaint = { ranges: AbstractRange[]; current: Range | null; windowed: boolean };

type MatchRequester = (text: string, pattern: RegExp, ready: (spans: MatchSpan[]) => void) => void;

function windowedSpans(
  placed: Placed,
  pattern: RegExp,
  requestMatches: MatchRequester,
): MatchSpan[] | null {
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

  return placed.matches.spans;
}

export function rowRanges(
  row: Element,
  pattern: RegExp,
  cache: RowCache,
  view: DOMRect | null,
  target: number | null,
  requestMatches: MatchRequester,
): RowPaint {
  const roots = cache.get(row) ?? [...row.querySelectorAll("[data-find-text]")].map(place);
  const paint: RowPaint = { ranges: [], current: null, windowed: false };
  const cursor = { at: 0 };

  cache.set(row, roots);

  for (const placed of roots) {
    if (placed.text.length <= WHOLE_TEXT_CHARS) {
      const found = wholeRanges(placed, pattern);
      const selected = target === null ? -1 : target - cursor.at;

      cursor.at += found.length;

      found.forEach((range, index) => {
        if (range === null) {
          return;
        }

        if (index === selected) {
          paint.current = liveRange(range);
        } else {
          paint.ranges.push(range);
        }
      });

      continue;
    }

    paint.windowed = true;

    const windows =
      view === null
        ? [{ start: 0, end: placed.text.length }]
        : segmentWindows(placed.segments, (at) => characterRect(placed, at), view);

    if (target === null && windows.length === 0) {
      continue;
    }

    const spans = windowedSpans(placed, pattern, requestMatches);

    if (spans === null) {
      return { ranges: [], current: null, windowed: true };
    }

    for (const { start, end, selected } of paintSpans(
      placed.text,
      pattern,
      windows,
      target,
      cursor,
      spans,
    )) {
      const range = selected ? spanRange(placed, start, end) : spanStatic(placed, start, end);

      if (range === null) {
        continue;
      }

      if (range instanceof Range) {
        paint.current = range;
      } else {
        paint.ranges.push(range);
      }
    }
  }

  return paint;
}
