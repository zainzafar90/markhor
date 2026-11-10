export type MentionToken = { start: number; end: number; path: string; folder: boolean };

const TOKEN = /(^|[\s([{>])@(?:"([^"\n]+)"|([^\s@"]+))/g;
const MAX_TOKENS = 50;

export function mentionTokens(text: string): MentionToken[] {
  const found: MentionToken[] = [];

  for (const match of text.matchAll(TOKEN)) {
    const path = match[2] ?? match[3] ?? "";
    const start = match.index + (match[1]?.length ?? 0);

    found.push({ start, end: match.index + match[0].length, path, folder: path.endsWith("/") });

    if (found.length === MAX_TOKENS) {
      break;
    }
  }

  return found;
}

/* takes one neighbouring space so words stay apart */
export function withoutMention(text: string, token: MentionToken): string {
  const after = text[token.end] === " " ? token.end + 1 : token.end;
  const before =
    after === token.end && text[token.start - 1] === " " ? token.start - 1 : token.start;

  return `${text.slice(0, before)}${text.slice(after)}`;
}
/* first occurrence wins, order kept */
export function uniqueMentions(text: string): MentionToken[] {
  const seen = new Set<string>();

  return mentionTokens(text).filter((token) => {
    if (seen.has(token.path)) {
      return false;
    }

    seen.add(token.path);

    return true;
  });
}
