/* nests across lines; unclosed runs to end */
export function containerEnd(text: string, start: number): number {
  let depth = 0;
  let inString = false;

  for (let at = start; at < text.length; at += 1) {
    const char = text[at];

    if (char === "\\") {
      at += 1;
    } else if (char === '"') {
      inString = !inString;
    } else if (!inString && (char === "[" || char === "{")) {
      depth += 1;
    } else if (!inString && (char === "]" || char === "}")) {
      depth -= 1;

      if (depth === 0) {
        return at + 1;
      }
    }
  }

  return text.length;
}
