/* matches kept; past it the pane says "200+" */
export const FILTER_LIMIT = 200;

export const MAX_QUERY = 256;

export type FilterResult = { paths: string[]; more: boolean };

type Hit = { index: number; score: number };

/* the listing array is the key: lowercased once per listing */
const lowered = new WeakMap<readonly string[], string[]>();

function lowerPaths(paths: readonly string[]): string[] {
  let held = lowered.get(paths);

  if (held === undefined) {
    held = paths.map((path) => path.toLowerCase());
    lowered.set(paths, held);
  }

  return held;
}

function isBoundary(text: string, at: number): boolean {
  const before = text[at - 1];

  return at === 0 || before === "/" || before === "-" || before === "_" || before === ".";
}

/* null: not a subsequence of the path */
function scorePath(text: string, query: string): number | null {
  const nameStart = text.lastIndexOf("/") + 1;
  let at = 0;
  let score = 0;
  let previous = -2;

  for (const letter of query) {
    at = text.indexOf(letter, at);

    if (at === -1) {
      return null;
    }

    score += at === previous + 1 ? 8 : 1;
    score += isBoundary(text, at) ? 6 : 0;
    score += at >= nameStart ? 4 : 0;
    previous = at;
    at += 1;
  }

  const inName = text.indexOf(query, nameStart) !== -1;

  return score + (inName ? 30 : 0) - text.length / 64;
}

function insertHit(best: Hit[], hit: Hit): void {
  let low = 0;
  let high = best.length;

  while (low < high) {
    const middle = (low + high) >> 1;

    if ((best[middle]?.score ?? 0) >= hit.score) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }

  best.splice(low, 0, hit);

  if (best.length > FILTER_LIMIT) {
    best.pop();
  }
}

/* null: no query, so no filter. Best match first */
export function filterPaths(paths: readonly string[], raw: string): FilterResult | null {
  const query = raw.slice(0, MAX_QUERY).replace(/\s+/g, "").toLowerCase();

  if (query === "") {
    return null;
  }

  const texts = lowerPaths(paths);
  const best: Hit[] = [];
  let matched = 0;

  for (let index = 0; index < texts.length; index += 1) {
    const score = scorePath(texts[index] ?? "", query);

    if (score === null) {
      continue;
    }

    matched += 1;

    const worst = best[best.length - 1];

    if (best.length < FILTER_LIMIT || (worst !== undefined && score > worst.score)) {
      insertHit(best, { index, score });
    }
  }

  return {
    paths: best.map((hit) => paths[hit.index] ?? ""),
    more: matched > FILTER_LIMIT,
  };
}
