function skipBlanks(line: string, at: number): number {
  let next = at;

  while (line[next] === " " || line[next] === "\t") {
    next += 1;
  }

  return next;
}

export function targetEnd(line: string, from: number): number | null {
  let at = skipBlanks(line, from);

  if (line[at] === "<") {
    const close = line.indexOf(">", at);

    if (close < 0) {
      return null;
    }

    at = close + 1;
  } else {
    at = bareTargetEnd(line, at);
  }

  at = skipBlanks(line, at);

  const closer = titleCloser(line[at]);

  if (closer !== null) {
    const length = quotedLength(line.slice(at + 1), closer);

    if (length === null) {
      return null;
    }

    at = skipBlanks(line, at + 1 + length);
  }

  return line[at] === ")" ? at + 1 : null;
}

function bareTargetEnd(line: string, from: number): number {
  let depth = 0;

  for (let at = from; at < line.length; at += 1) {
    const c = line[at] ?? "";

    if (c === "\\") {
      at += 1;
    } else if (c === "(") {
      depth += 1;
    } else if (c === ")" && depth === 0) {
      return at;
    } else if (c === ")") {
      depth -= 1;
    } else if (/\s/.test(c)) {
      return at;
    }
  }

  return line.length;
}

function titleCloser(open: string | undefined): string | null {
  if (open === '"' || open === "'") {
    return open;
  }

  return open === "(" ? ")" : null;
}

/* length through the closing mark, honoring backslashes */
function quotedLength(text: string, closer: string): number | null {
  for (let at = 0; at < text.length; at += 1) {
    if (text[at] === "\\") {
      at += 1;
    } else if (text[at] === closer) {
      return at + 1;
    }
  }

  return null;
}
