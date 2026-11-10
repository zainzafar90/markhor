export type PrToken = { start: number; end: number; number: number; url: string };

/* the link prInsert writes; github pull urls only */
const TOKEN = /\[#(\d{1,9}) [^\]\n]*\]\((https:\/\/[^\s()]+\/pull\/\d{1,9})\) ?/g;
const MAX_TOKENS = 20;

export function prTokens(text: string): PrToken[] {
  const found: PrToken[] = [];

  for (const match of text.matchAll(TOKEN)) {
    const [, digits, url] = match;

    if (digits === undefined || url === undefined) {
      continue;
    }

    found.push({
      start: match.index,
      end: match.index + match[0].length,
      number: Number(digits),
      url,
    });

    if (found.length === MAX_TOKENS) {
      break;
    }
  }

  return found;
}

export function withoutPr(text: string, token: PrToken): string {
  return `${text.slice(0, token.start)}${text.slice(token.end)}`;
}
