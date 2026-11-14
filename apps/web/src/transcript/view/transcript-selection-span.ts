export type SelectionSpan = { first: number; last: number };

/* a select-all of a huge chat must not mount it all */
const MAX_SPAN_ROWS = 200;

export function sameSpan(a: SelectionSpan | null, b: SelectionSpan | null): boolean {
  return a === b || (a !== null && b !== null && a.first === b.first && a.last === b.last);
}

/* the rows a selection touches, first to last */
export function spanOf(indices: readonly number[]): SelectionSpan | null {
  if (indices.length === 0) {
    return null;
  }

  return { first: Math.min(...indices), last: Math.max(...indices) };
}

/* a selection keeps its rows mounted: scrolling never drops its ends */
export function withSelectionSpan(
  indices: readonly number[],
  span: SelectionSpan | null,
  count: number,
): number[] {
  if (span === null) {
    return [...indices];
  }

  const last = Math.min(span.last, count - 1, span.first + MAX_SPAN_ROWS - 1);
  const kept = new Set(indices);

  for (let index = Math.max(0, span.first); index <= last; index += 1) {
    kept.add(index);
  }

  return [...kept].sort((a, b) => a - b);
}
