let last: { text: string; offsets: readonly number[] } | null = null;

export function lineOffsets(text: string): readonly number[] {
  if (last !== null && last.text === text) {
    return last.offsets;
  }

  const offsets = [0];

  for (let at = text.indexOf("\n"); at !== -1; at = text.indexOf("\n", at + 1)) {
    offsets.push(at + 1);
  }

  last = { text, offsets };

  return offsets;
}

/* the same count as splitting at every newline */
export function lineCountOf(text: string): number {
  return lineOffsets(text).length;
}

export function withoutBreak(text: string): string {
  return text.endsWith("\n") ? text.slice(0, -1) : text;
}

/* lines from..to-1, trailing newline kept */
export function textSlice(text: string, from: number, to: number): string {
  const offsets = lineOffsets(text);

  return text.slice(offsets[from] ?? text.length, offsets[to] ?? text.length);
}
