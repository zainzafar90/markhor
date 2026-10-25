import type { SavedSearch } from "./project-search-store.ts";

/* answers are up to 240 KiB each; the oldest chat's search goes first */
const MAX_SAVED = 6;

const saved = new Map<string, SavedSearch>();

export function savedKey(envKey: string, conversationId: string): string {
  return `${envKey}:${conversationId}`;
}

export function readSaved(key: string): SavedSearch | undefined {
  return saved.get(key);
}

/* kept for the page session: Esc closes the panel, not the query */
export function writeSaved(key: string, value: SavedSearch): void {
  saved.delete(key);
  saved.set(key, value);

  const oldest = saved.keys().next();

  if (saved.size > MAX_SAVED && !oldest.done) {
    saved.delete(oldest.value);
  }
}
