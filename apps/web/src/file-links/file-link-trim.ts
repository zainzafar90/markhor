const OPENERS = "([{<";
const CLOSERS = ")]}>";
const TRAILING = ".,;:!?";

/* closers minus openers per bracket pair */
function balances(text: string): number[] {
  const open = [...CLOSERS].map(() => 0);

  for (const char of text) {
    const at = OPENERS.indexOf(char);
    const closing = CLOSERS.indexOf(char);

    if (at >= 0) {
      open[at] = (open[at] ?? 0) - 1;
    } else if (closing >= 0) {
      open[closing] = (open[closing] ?? 0) + 1;
    }
  }

  return open;
}

export function trimmedSpan(token: string): { start: number; end: number } {
  let start = 0;
  let end = token.length;

  while (start < end && OPENERS.includes(token[start] ?? "")) {
    start += 1;
  }

  const open = balances(token.slice(start, end));

  while (end > start) {
    const last = token[end - 1] ?? "";
    const pair = CLOSERS.indexOf(last);
    const closes = pair >= 0 && (open[pair] ?? 0) > 0;

    if (!closes && !TRAILING.includes(last)) {
      break;
    }

    if (pair >= 0) {
      open[pair] = (open[pair] ?? 0) - 1;
    }

    end -= 1;
  }

  return { start, end };
}
