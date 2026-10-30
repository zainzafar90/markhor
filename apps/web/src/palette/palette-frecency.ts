export type FrecencyEntry = { readonly count: number; readonly last: number };

export type FrecencyTable = ReadonlyMap<string, FrecencyEntry>;

export type FrecencyStorage = Pick<Storage, "getItem" | "setItem">;

export const FRECENCY_KEY = "markhor.palette-frecency";

export const FRECENCY_LIMIT = 300;

const MAX_COUNT = 1000;

const DAY_MS = 86_400_000;

/* recency buckets, newest first: days and weight */
const BUCKETS: readonly (readonly [number, number])[] = [
  [4, 1],
  [14, 0.7],
  [31, 0.5],
  [90, 0.3],
];

export function frecencyScore(entry: FrecencyEntry | undefined, now: number): number {
  if (!entry) {
    return 0;
  }

  const days = Math.max(0, now - entry.last) / DAY_MS;
  const weight = BUCKETS.find(([limit]) => days < limit)?.[1] ?? 0.1;

  return entry.count * weight;
}

/* keeps the highest-scoring entries */
export function pruneFrecency(table: FrecencyTable, now: number, limit: number): FrecencyTable {
  if (table.size <= limit) {
    return table;
  }

  const kept = [...table]
    .toSorted(([, one], [, two]) => frecencyScore(two, now) - frecencyScore(one, now))
    .slice(0, limit);

  return new Map(kept);
}

export function recordUse(
  table: FrecencyTable,
  key: string,
  now: number,
  limit = FRECENCY_LIMIT,
): FrecencyTable {
  const count = Math.min(MAX_COUNT, (table.get(key)?.count ?? 0) + 1);
  const next = new Map(table);

  next.delete(key);
  next.set(key, { count, last: now });

  if (next.size <= limit) {
    return next;
  }

  /* the new pick always survives pruning */
  const others = new Map(next);

  others.delete(key);
  return new Map([...pruneFrecency(others, now, limit - 1), [key, { count, last: now }]]);
}

function readEntry(value: unknown): FrecencyEntry | null {
  if (!Array.isArray(value) || value.length !== 2) {
    return null;
  }

  const [count, last]: unknown[] = value;

  if (typeof count !== "number" || typeof last !== "number" || !Number.isFinite(last)) {
    return null;
  }

  return Number.isInteger(count) && count > 0 && count <= MAX_COUNT ? { count, last } : null;
}

/* stored data is untrusted; bad entries are dropped */
export function parseFrecency(raw: string | null, now: number): FrecencyTable {
  if (raw === null) {
    return new Map();
  }

  try {
    const value: unknown = JSON.parse(raw);
    const table = new Map<string, FrecencyEntry>();

    for (const [key, entry] of Object.entries(
      typeof value === "object" && value !== null ? value : {},
    )) {
      const read = readEntry(entry);

      if (read && key.length <= 200) {
        table.set(key, read);
      }
    }

    return pruneFrecency(table, now, FRECENCY_LIMIT);
  } catch (error) {
    console.warn("palette: frecency data is not valid JSON", error);
    return new Map();
  }
}

export function serializeFrecency(table: FrecencyTable): string {
  return JSON.stringify(
    Object.fromEntries([...table].map(([key, entry]) => [key, [entry.count, entry.last]])),
  );
}

/* even touching localStorage can throw */
export function frecencyStorage(): FrecencyStorage | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage;
  } catch {
    return null;
  }
}

export function readFrecency(storage: FrecencyStorage | null, now: number): FrecencyTable {
  try {
    return parseFrecency(storage?.getItem(FRECENCY_KEY) ?? null, now);
  } catch (error) {
    console.warn("palette: could not read frecency", error);
    return new Map();
  }
}

export function writeFrecency(storage: FrecencyStorage | null, table: FrecencyTable): void {
  try {
    storage?.setItem(FRECENCY_KEY, serializeFrecency(table));
  } catch (error) {
    console.warn("palette: could not save frecency", error);
  }
}
