/* none of Claude's own words are reused */
export const STATUS_WORDS = [
  "Brewing",
  "Tinkering",
  "Untangling",
  "Mulling",
  "Sifting",
  "Weaving",
  "Charting",
  "Distilling",
  "Rummaging",
  "Kneading",
  "Sketching",
  "Stirring",
] as const;

export const WORD_MS = 2_800;

export const REDUCED_WORD = "Working";

/* FNV-1a: stable across runs and platforms */
export function seedOf(turnId: string): number {
  let hash = 0x811c9dc5;

  for (const char of turnId) {
    hash = Math.imul(hash ^ (char.codePointAt(0) ?? 0), 0x01000193) >>> 0;
  }

  return hash;
}

export function statusWord(turnId: string, elapsedMs: number, reduced: boolean): string {
  if (reduced) {
    return `${REDUCED_WORD}…`;
  }

  const step = elapsedMs > 0 ? Math.floor(elapsedMs / WORD_MS) : 0;
  const word = STATUS_WORDS[(seedOf(turnId) + step) % STATUS_WORDS.length] ?? REDUCED_WORD;

  return `${word}…`;
}
