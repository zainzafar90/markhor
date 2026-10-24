import type { MdDocument } from "./markdown-tree.ts";

export const CACHE_BUDGET_BYTES = 16 * 1024 * 1024;

type Entry = { text: string; doc: MdDocument; bytes: number; owner: string };

export type MarkdownCache = {
  get(text: string): MdDocument | undefined;
  put(text: string, doc: MdDocument, bytes: number, owner: string): void;
  delete(text: string): void;
  usedBytes(): number;
  size(): number;
};

/* cyrb53: fast 53-bit string hash */
export function contentHash(text: string): string {
  let h1 = 0xdeadbeef;
  let h2 = 0x41c6ce57;

  for (let index = 0; index < text.length; index += 1) {
    const code = text.charCodeAt(index);

    h1 = Math.imul(h1 ^ code, 2654435761);
    h2 = Math.imul(h2 ^ code, 1597334677);
  }

  h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909);
  h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909);

  return `${text.length}:${(4294967296 * (2097151 & h2) + (h1 >>> 0)).toString(36)}`;
}

/* Map order is recency order */
export function createMarkdownCache(budgetBytes: number = CACHE_BUDGET_BYTES): MarkdownCache {
  const entries = new Map<string, Entry>();
  const newestByOwner = new Map<string, string>();
  let used = 0;

  function drop(key: string, entry: Entry): void {
    entries.delete(key);
    used -= entry.bytes;

    if (newestByOwner.get(entry.owner) === key) {
      newestByOwner.delete(entry.owner);
    }
  }

  /* a streamed prefix is never asked for again */
  function dropOlderPrefix(owner: string, text: string): void {
    const key = newestByOwner.get(owner);
    const entry = key === undefined ? undefined : entries.get(key);

    if (key !== undefined && entry && text.startsWith(entry.text)) {
      drop(key, entry);
    }
  }

  return {
    get(text) {
      const key = contentHash(text);
      const entry = entries.get(key);

      /* a hash collision must never show other text */
      if (!entry || entry.text !== text) {
        return undefined;
      }

      entries.delete(key);
      entries.set(key, entry);

      return entry.doc;
    },
    put(text, doc, bytes, owner) {
      const key = contentHash(text);
      const previous = entries.get(key);

      if (previous) {
        drop(key, previous);
      }

      dropOlderPrefix(owner, text);

      if (bytes > budgetBytes) {
        return;
      }

      entries.set(key, { text, doc, bytes, owner });
      newestByOwner.set(owner, key);
      used += bytes;

      for (const [oldest, entry] of entries) {
        if (used <= budgetBytes) {
          break;
        }

        drop(oldest, entry);
      }
    },
    delete(text) {
      const key = contentHash(text);
      const entry = entries.get(key);

      if (entry?.text === text) {
        drop(key, entry);
      }
    },
    usedBytes: () => used,
    size: () => entries.size,
  };
}
