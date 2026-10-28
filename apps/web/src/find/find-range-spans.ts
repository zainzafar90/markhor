import { matchSpans, type MatchSpan } from "./find-match.ts";

export type PaintSpan = { start: number; end: number; selected: boolean };

type Window = { start: number; end: number };

function firstOverlap(spans: readonly MatchSpan[], start: number): number {
  let low = 0;
  let high = spans.length;

  while (low < high) {
    const middle = Math.floor((low + high) / 2);

    if ((spans[middle]?.end ?? Infinity) <= start) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }

  return low;
}

export function* paintSpans(
  text: string,
  pattern: RegExp,
  windows: readonly Window[],
  target: number | null,
  cursor: { at: number },
  spans: readonly MatchSpan[] = matchSpans(text, pattern),
): Generator<PaintSpan> {
  const selectedIndex = target === null ? -1 : target - cursor.at;
  const indexes = new Set<number>();

  cursor.at += spans.length;

  if (selectedIndex >= 0 && selectedIndex < spans.length) {
    indexes.add(selectedIndex);
  }

  for (const window of windows) {
    for (let index = firstOverlap(spans, window.start); index < spans.length; index += 1) {
      const span = spans[index];

      if (span === undefined || span.start >= window.end) {
        break;
      }

      indexes.add(index);
    }
  }

  for (const index of [...indexes].toSorted((a, b) => a - b)) {
    const span = spans[index];

    if (span !== undefined) {
      yield { ...span, selected: index === selectedIndex };
    }
  }
}
