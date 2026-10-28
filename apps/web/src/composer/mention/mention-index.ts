import { queryTokens } from "../../palette/palette-rank.ts";

/* folders end with a slash */
export type MentionEntry = { path: string; lower: string; nameAt: number; folder: boolean };

export type MentionRanked = { entries: MentionEntry[]; more: boolean };

export const MENTION_LIMIT = 20;

/* a typed folder path drills into it */
const PATH = 5;
const NAME = 4;
const WORD = 3;
const INSIDE = 2;

function entry(path: string, folder: boolean): MentionEntry {
  const trimmed = folder ? path.slice(0, -1) : path;

  return { path, lower: path.toLowerCase(), nameAt: trimmed.lastIndexOf("/") + 1, folder };
}

/* built once per listing, not per keystroke */
export function mentionIndex(files: readonly string[]): MentionEntry[] {
  const folders = new Set<string>();

  for (const file of files) {
    let slash = file.indexOf("/");

    while (slash !== -1) {
      folders.add(file.slice(0, slash + 1));
      slash = file.indexOf("/", slash + 1);
    }
  }

  return [
    ...[...folders].toSorted().map((path) => entry(path, true)),
    ...files.map((path) => entry(path, false)),
  ];
}

function tokenScore(item: MentionEntry, token: string): number {
  if (item.lower.startsWith(token)) {
    return PATH;
  }

  const at = item.lower.indexOf(token, item.nameAt);

  if (at === item.nameAt) {
    return NAME;
  }

  const found = at === -1 ? item.lower.indexOf(token) : at;

  if (found === -1) {
    let from = 0;

    for (const char of token) {
      const next = item.lower.indexOf(char, from);

      if (next === -1) {
        return 0;
      }

      from = next + char.length;
    }

    return 1;
  }

  return found === 0 || "/-_. ".includes(item.lower[found - 1] ?? "") ? WORD : INSIDE;
}

function score(item: MentionEntry, tokens: readonly string[]): number {
  let total = 0;

  for (const token of tokens) {
    const one = tokenScore(item, token);

    if (one === 0) {
      return 0;
    }

    total += one;
  }

  return total;
}

/* shallower paths win ties, then listing order */
function better(one: { item: MentionEntry; score: number }, two: typeof one): boolean {
  if (one.score !== two.score) {
    return one.score > two.score;
  }

  return one.item.nameAt < two.item.nameAt;
}

/* top rows by bounded insertion: no full sort */
export function rankMentions(index: readonly MentionEntry[], query: string): MentionRanked {
  const tokens = queryTokens(query);
  const top: { item: MentionEntry; score: number }[] = [];
  let matched = 0;

  for (const item of index) {
    const found = tokens.length === 0 ? Number(item.nameAt === 0) : score(item, tokens);

    if (found === 0) {
      continue;
    }

    matched += 1;

    const candidate = { item, score: found };
    const at = top.findIndex((kept) => better(candidate, kept));

    if (at !== -1) {
      top.splice(at, 0, candidate);
      top.length = Math.min(top.length, MENTION_LIMIT);
    } else if (top.length < MENTION_LIMIT) {
      top.push(candidate);
    }
  }

  return { entries: top.map((kept) => kept.item), more: matched > MENTION_LIMIT };
}

/* quoted when the path has spaces */
export function mentionInsert(item: MentionEntry): string {
  const path = /\s/.test(item.path) ? `"${item.path}"` : item.path;

  return item.folder ? `@${path}` : `@${path} `;
}
