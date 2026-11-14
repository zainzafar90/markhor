/* same list, order and timing as the phone */
export const STATUS_WORDS = [
  "Brewing",
  "Tinkering",
  "Spelunking",
  "Percolating",
  "Foraging",
  "Whittling",
  "Simmering",
  "Untangling",
  "Conjuring",
  "Rummaging",
  "Distilling",
  "Sketching",
] as const;

export const WORD_MS = 2_800;

export const REDUCED_WORD = "Working";

const FNV_OFFSET = 0xcbf29ce484222325n;
const FNV_PRIME = 0x100000001b3n;
const U64 = 0xffffffffffffffffn;

/* FNV-1a 64 over UTF-8: clients start on one word */
export function startOf(turnId: string): number {
  let hash = FNV_OFFSET;

  for (const byte of new TextEncoder().encode(turnId)) {
    hash = ((hash ^ BigInt(byte)) * FNV_PRIME) & U64;
  }

  return Number(hash % BigInt(STATUS_WORDS.length));
}

export function statusWord(turnId: string, elapsedMs: number, reduced: boolean): string {
  if (reduced) {
    return `${REDUCED_WORD}…`;
  }

  const step = elapsedMs > 0 ? Math.floor(elapsedMs / WORD_MS) : 0;
  const word = STATUS_WORDS[(startOf(turnId) + step) % STATUS_WORDS.length] ?? REDUCED_WORD;

  return `${word}…`;
}
