/* matches by block, oldest first; starts are running totals */
export type MatchList = {
  ordinals: readonly number[];
  counts: readonly number[];
  starts: readonly number[];
  total: number;
};

/* k: the match's place inside its block */
export type MatchRef = { ordinal: number; k: number };

export const NO_MATCHES: MatchList = { ordinals: [], counts: [], starts: [], total: 0 };

export function matchList(ordinals: readonly number[], counts: readonly number[]): MatchList {
  const starts: number[] = [];
  let total = 0;

  for (const count of counts) {
    starts.push(total);
    total += count;
  }

  return { ordinals, counts, starts, total };
}

/* first position whose value is at least target */
function lowerBound(values: readonly number[], target: number): number {
  let low = 0;
  let high = values.length;

  while (low < high) {
    const middle = (low + high) >> 1;

    if ((values[middle] ?? 0) < target) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }

  return low;
}

export function refAt(list: MatchList, index: number): MatchRef | null {
  if (index < 0 || index >= list.total) {
    return null;
  }

  const block = lowerBound(list.starts, index + 1) - 1;
  const ordinal = list.ordinals[block];
  const start = list.starts[block];

  return ordinal === undefined || start === undefined ? null : { ordinal, k: index - start };
}

/* a vanished match lands on the next one, else the last */
export function indexOf(list: MatchList, ref: MatchRef): number | null {
  if (list.total === 0) {
    return null;
  }

  const block = lowerBound(list.ordinals, ref.ordinal);
  const start = list.starts[block];
  const count = list.counts[block] ?? 0;

  if (start === undefined) {
    return list.total - 1;
  }

  if (list.ordinals[block] !== ref.ordinal) {
    return start;
  }

  return start + Math.min(ref.k, count - 1);
}

/* skip: matches of the top block already above it */
export type ViewportStart = { ordinal: number; skip: number };

export const NO_VIEWPORT = (): ViewportStart | null => null;

/* first match at or below the viewport top, wrapping */
export function firstFrom(list: MatchList, start: ViewportStart | null): number | null {
  if (list.total === 0) {
    return null;
  }

  const block = lowerBound(list.ordinals, start?.ordinal ?? 0);
  const first = list.starts[block];

  if (first === undefined) {
    return 0;
  }

  const count = list.counts[block] ?? 0;
  const skip =
    start !== null && list.ordinals[block] === start.ordinal ? Math.min(start.skip, count) : 0;

  return first + skip < list.total ? first + skip : 0;
}

export function stepIndex(index: number, total: number, delta: 1 | -1): number {
  return (((index + delta) % total) + total) % total;
}

/* server blocks below floor, plus local counts at or above it */
export function withLocal(
  server: MatchList,
  floor: number,
  local: ReadonlyMap<number, number>,
): MatchList {
  const entries: [number, number][] = [];

  server.ordinals.forEach((ordinal, block) => {
    if (!local.has(ordinal)) {
      entries.push([ordinal, server.counts[block] ?? 0]);
    }
  });

  for (const [ordinal, count] of local) {
    if (count > 0 && ordinal >= floor) {
      entries.push([ordinal, count]);
    }
  }

  entries.sort((left, right) => left[0] - right[0]);

  return matchList(
    entries.map((entry) => entry[0]),
    entries.map((entry) => entry[1]),
  );
}

export function withoutBlock(list: MatchList, ordinal: number): MatchList {
  const ordinals: number[] = [];
  const counts: number[] = [];

  list.ordinals.forEach((value, block) => {
    if (value !== ordinal) {
      ordinals.push(value);
      counts.push(list.counts[block] ?? 0);
    }
  });

  return matchList(ordinals, counts);
}
