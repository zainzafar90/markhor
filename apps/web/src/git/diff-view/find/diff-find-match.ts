export type TextSpan = { start: number; end: number };

export const MAX_SPANS_PER_LINE = 200;

/* literal, case-insensitive; never a regex */
export function findSpans(text: string, query: string): TextSpan[] {
  if (query === "") {
    return [];
  }

  const hay = text.toLowerCase();
  const needle = query.toLowerCase();
  const spans: TextSpan[] = [];
  let at = hay.indexOf(needle);

  while (at !== -1 && spans.length < MAX_SPANS_PER_LINE) {
    spans.push({ start: at, end: at + needle.length });
    at = hay.indexOf(needle, at + needle.length);
  }

  return spans;
}

/* wraps at both ends; no matches gives -1 */
export function stepIndex(current: number, count: number, direction: 1 | -1): number {
  if (count === 0) {
    return -1;
  }

  if (current < 0) {
    return direction === 1 ? 0 : count - 1;
  }

  return (current + direction + count) % count;
}

export function positionLabel(current: number, count: number, query: string): string {
  if (query === "") {
    return "";
  }

  return count === 0 ? "No matches" : `${current + 1} of ${count}`;
}

/* keeps the selected match across rebuilds */
export function keptIndex<T>(
  previous: T | undefined,
  next: readonly T[],
  same: (left: T, right: T) => boolean,
): number {
  const at = previous === undefined ? -1 : next.findIndex((item) => same(previous, item));

  return at === -1 ? stepIndex(-1, next.length, 1) : at;
}
