export const MAX_MATCHES = 1000;

export type Match = { row: number; col: number; length: number };

export function findMatches(lines: readonly string[], query: string): Match[] {
  if (query === "") {
    return [];
  }

  const needle = query.toLowerCase();
  const found: Match[] = [];

  for (const [row, line] of lines.entries()) {
    const haystack = line.toLowerCase();
    let col = haystack.indexOf(needle);

    while (col !== -1) {
      if (found.length >= MAX_MATCHES) {
        return found;
      }

      found.push({ row, col, length: needle.length });
      col = haystack.indexOf(needle, col + needle.length);
    }
  }

  return found;
}

/* null when nothing matched; wraps at both ends */
export function stepMatch(count: number, current: number | null, direction: 1 | -1): number | null {
  if (count === 0) {
    return null;
  }

  if (current === null) {
    return direction === 1 ? 0 : count - 1;
  }

  return (current + direction + count) % count;
}
