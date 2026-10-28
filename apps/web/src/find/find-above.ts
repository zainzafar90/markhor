import { place, spanRange, type Segment } from "./find-ranges.ts";

export function countMatchesAbove(
  text: string,
  pattern: RegExp,
  segments: readonly Segment[],
  top: number,
  bottom: (start: number, end: number) => number,
): number {
  const limits = segments.map((segment) => {
    let low = segment.start;
    let high = segment.end;

    while (low < high) {
      const middle = Math.floor((low + high) / 2);

      if (bottom(middle, middle + 1) <= top) {
        low = middle + 1;
      } else {
        high = middle;
      }
    }

    return low;
  });
  let count = 0;
  let at = 0;

  for (const found of text.matchAll(pattern)) {
    const end = found.index + found[0].length;

    while (at < segments.length && (segments[at]?.end ?? 0) <= found.index) {
      at += 1;
    }

    const segment = segments[at];
    const inside = segment !== undefined && found.index >= segment.start && end <= segment.end;
    const above = inside ? end <= (limits[at] ?? 0) : bottom(found.index, end) <= top;

    if (above) {
      count += 1;
    }
  }

  return count;
}

export function rowMatchesAbove(row: Element, pattern: RegExp, top: number): number {
  let count = 0;

  for (const root of row.querySelectorAll("[data-find-text]")) {
    const placed = place(root);

    count += countMatchesAbove(
      placed.text,
      pattern,
      placed.segments,
      top,
      (start, end) => spanRange(placed, start, end)?.getBoundingClientRect().bottom ?? Infinity,
    );
  }

  return count;
}
