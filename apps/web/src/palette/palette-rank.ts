import { frecencyScore, type FrecencyTable } from "./palette-frecency.ts";
import type { PaletteItem } from "./palette-item.ts";

const PREFIX = 3;
const WORD = 2;
const SUBSTRING = 1;
const SECONDARY_WEIGHT = 0.6;

/* match quality always outranks frecency */
const TIER = 1000;
const MAX_BOOST = 999;

export function queryTokens(query: string): string[] {
  return query
    .toLowerCase()
    .split(/\s+/)
    .filter((token) => token !== "");
}

function isWordStart(field: string, at: number): boolean {
  return at === 0 || !/[\p{L}\p{N}]/u.test(field[at - 1] ?? "");
}

/* 3 prefix, 2 word, 1 substring, 0 none */
export function fieldMatch(field: string, token: string): number {
  let at = field.indexOf(token);

  if (at === -1) {
    return 0;
  }

  if (at === 0) {
    return PREFIX;
  }

  while (at !== -1) {
    if (isWordStart(field, at)) {
      return WORD;
    }

    at = field.indexOf(token, at + 1);
  }

  return SUBSTRING;
}

/* each token must match a field; 0 excludes */
export function matchScore(search: readonly string[], tokens: readonly string[]): number {
  let total = 0;

  for (const token of tokens) {
    let best = 0;

    search.forEach((field, index) => {
      const weight = index === 0 ? 1 : SECONDARY_WEIGHT;

      best = Math.max(best, fieldMatch(field, token) * weight);
    });

    if (best === 0) {
      return 0;
    }

    total += best;
  }

  return Math.round(total * 10);
}

export function frecencyBoost(table: FrecencyTable, key: string, now: number): number {
  return Math.min(MAX_BOOST, Math.round(frecencyScore(table.get(key), now) * 10));
}

/* the whole query is the title, so it leads the list */
function isExactTitle(item: PaletteItem, tokens: readonly string[]): boolean {
  return item.search[0] === tokens.join(" ");
}

export type RankContext = { frecency: FrecencyTable; now: number };

/* stable: equal scores keep the input order */
export function rankItems(
  items: readonly PaletteItem[],
  query: string,
  context: RankContext,
  limit = Number.POSITIVE_INFINITY,
): PaletteItem[] {
  const tokens = queryTokens(query);
  const scored: { item: PaletteItem; score: number; exact: boolean }[] = [];

  if (tokens.length === 0) {
    return items.slice(0, limit);
  }

  for (const item of items) {
    const match = matchScore(item.search, tokens);

    if (match > 0) {
      scored.push({
        item,
        score: match * TIER + frecencyBoost(context.frecency, item.key, context.now),
        exact: isExactTitle(item, tokens),
      });
    }
  }

  return scored
    .toSorted((one, two) => Number(two.exact) - Number(one.exact) || two.score - one.score)
    .slice(0, limit)
    .map((each) => each.item);
}
