type Splittable = { label: string; current: boolean; star: { pressed: boolean } | null };

export type RecencySplit<T> = { current: T[]; older: T[] };

const VERSION = /\d+(?:\.\d+)*(?!\w)/;

type Parsed = { family: string; version: number[] };

/* "Opus 5.5" is family "Opus", version [5, 5] */
function parse(label: string): Parsed | null {
  const found = VERSION.exec(label);

  if (found === null || label.startsWith("Default")) {
    return null;
  }

  const family = label
    .replace(VERSION, " ")
    .replace(/[-\s]+/g, " ")
    .trim();

  return { family, version: found[0].split(".").map(Number) };
}

function compare(left: number[], right: number[]): number {
  for (let at = 0; at < Math.max(left.length, right.length); at += 1) {
    const diff = (left[at] ?? 0) - (right[at] ?? 0);

    if (diff !== 0) {
      return diff;
    }
  }

  return 0;
}

function newestByFamily(parsed: readonly (Parsed | null)[]): Map<string, number[]> {
  const newest = new Map<string, number[]>();

  for (const each of parsed) {
    const top = each === null ? undefined : newest.get(each.family);

    if (each !== null && (top === undefined || compare(each.version, top) > 0)) {
      newest.set(each.family, each.version);
    }
  }

  return newest;
}

/* newest per family, selected, starred stay current */
export function splitByRecency<T extends Splittable>(rows: readonly T[]): RecencySplit<T> {
  const parsed = rows.map((row) => parse(row.label));
  const newest = newestByFamily(parsed);
  const split: RecencySplit<T> = { current: [], older: [] };

  rows.forEach((row, at) => {
    const each = parsed[at] ?? null;
    const top = each === null ? undefined : newest.get(each.family);
    const keep = each === null || top === undefined || compare(each.version, top) === 0;

    (keep || row.current || row.star?.pressed === true ? split.current : split.older).push(row);
  });

  return split;
}
