import { EMPTY_INPUT, type SearchInput } from "./project-search-queries.ts";
import { readSaved, savedKey, writeSaved } from "./project-search-saved.ts";

/* the in: filter reads one word */
export function scopedSearchInput(
  previous: SearchInput | undefined,
  folder: string,
): SearchInput | null {
  if (folder === "" || /\s/.test(folder)) {
    return null;
  }

  return { ...(previous ?? EMPTY_INPUT), raw: `in:${folder} ` };
}

/* true when the dialog will open scoped */
export function seedScopedSearch(envKey: string, conversationId: string, folder: string): boolean {
  const key = savedKey(envKey, conversationId);
  const saved = readSaved(key);
  const input = scopedSearchInput(saved?.input, folder);

  if (input === null) {
    return false;
  }

  writeSaved(key, { input, results: null });

  return true;
}
