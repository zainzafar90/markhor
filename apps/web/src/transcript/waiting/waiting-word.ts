export const WAITING_WORDS = [
  "Thinking",
  "Reading",
  "Considering",
  "Working",
  "Checking",
  "Planning",
] as const;

export const WORD_MS = 2_400;

export function waitingWord(elapsedMs: number, reduced: boolean): string {
  if (reduced || elapsedMs < 0) {
    return WAITING_WORDS[0];
  }

  return WAITING_WORDS[Math.floor(elapsedMs / WORD_MS) % WAITING_WORDS.length] ?? WAITING_WORDS[0];
}
